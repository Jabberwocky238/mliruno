//! llvm 整数运算、比较、选择、扩展与截断、常量的 [`Select`]（与目标无关的展开写一次）。
//!
//! 值的约定：一律 64 位运算，`i8` / `i16` / `i32` 回绕的运算（加、减、乘、左移）后补一次符号扩展，
//! 无符号的除法、余数、右移先零扩展；`i1` 的加减即异或、乘即与。右边是常量且放得进目标的立即数时用立即数形式
//! （[`ISel::imm_arith`] / [`ISel::imm_logic`]）。除法、余数由目标给（[`ISel::divrem`]）。

use mlircontext::{OpId, Ty, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::dialects::{arith, index};

use super::cmp::{IntCmp, IntCompare, choice, cond_branch_condition, int_compare};
use super::wide;
use super::float::{fcmp_flags, fcmp_single, fconst, fselect, fzero, FpWidth};
use super::{HighBits, ISel, ISelTarget, Select, SelectRule, int_cond, value_width, wide_of};
use crate::{Rewriter, RuleTable};

/// 二元运算：转换并替换 `op`；类型不支持时返回 `false`
/// 乘法 `mul` 的结果只被同一块里的一个 `add`（任一边）或 `sub`（右边）用一次：返回那个使用者（乘加 / 乘减合成一条，
/// 同 LLVM 的 `madd` / `msub`）
/// `i64` 乘法 `mul` 能用 [`ISel::mul_u32`]：两边各是 `i32` 的 `zext`（给出源与只被这次乘法用的 `zext`）或 0..=`u32::MAX` 的常量，
/// 且至少一边是 `zext`。只认源恰为 32 位的：更窄的源按约定是符号扩展的，低 32 位不等于零扩展的值
/// `umull` 的一边：还没转换的 `zext i32`（llvm 的源，只被这次乘法用时连 zext 一起删），或已经转换成 32 位零扩展的
/// 寄存器值（[`ISel::u32_src`]：转换会立即改接使用者，先转换了的 zext 按 llvm op 认不出）
#[derive(Clone, Copy)]
enum U32Src {
    Llvm(ValueId, Option<OpId>),
    Reg(ValueId),
}

fn mul_u32_parts<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, mul: OpId) -> Option<[U32Src; 2]> {
    if !E::FEATURES.mul_u32 {
        return None;
    }
    let ssa = e.rw().ssa();
    let m = ssa.op(mul).get::<llvm::MulOp>()?;
    if E::width_of(ssa.interners().legacy_type(m.res)) != Some(64) {
        return None;
    }
    let part = |v: ValueId| -> Option<U32Src> {
        let d = ssa.value(v).defining_op()?;
        let z = ssa.op(d).get::<llvm::ZExtOp>()?;
        (ssa.value(z.arg).ty().int_width().map(|(w, _)| w) == Some(32)).then(|| U32Src::Llvm(z.arg, (ssa.value(v).uses().len() == 1).then_some(d)))
    };
    // 已转换的一边：类型转换的输入是目标的 32 位零扩展
    let cast_in = |v: ValueId| -> Option<ValueId> {
        let c = ssa.value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()?;
        match c.inputs[..] {
            [x] => Some(x),
            _ => None,
        }
    };
    let (pa, pb) = (part(m.lhs), part(m.rhs));
    let (ca, cb) = (cast_in(m.lhs), cast_in(m.rhs));
    let (lhs, rhs) = (m.lhs, m.rhs);
    let pa = pa.or_else(|| ca.and_then(|x| e.u32_src(x)).map(U32Src::Reg));
    let pb = pb.or_else(|| cb.and_then(|x| e.u32_src(x)).map(U32Src::Reg));
    let small = |k: Option<i64>| k.is_some_and(|k| (0..=i64::from(u32::MAX)).contains(&k));
    match (pa, pb) {
        (Some(a), Some(b)) => Some([a, b]),
        (Some(a), None) if small(e.const_int(rhs)) => Some([a, U32Src::Llvm(rhs, None)]),
        (None, Some(b)) if small(e.const_int(lhs)) => Some([U32Src::Llvm(lhs, None), b]),
        _ => None,
    }
}

/// `v` 是 `i1` 常量时的值
fn bool_const(ssa: &mlirformat::SsaCfg<'_>, v: ValueId) -> Option<bool> {
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    match &c.value {
        mlircontext::Attribute::Bool(b) => Some(*b),
        a @ mlircontext::Attribute::Int { .. } => Some(a.as_bool().unwrap_or(false)),
        _ => None,
    }
}

/// 条件链的节点 `v`：`i1` 的 `and` / `or`，或者 Rust 短路的 `select x, y, false` / `select x, true, y`：（是与, 两边）
fn logic_of<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<(bool, ValueId, ValueId)> {
    let ssa = rw.ssa();
    let d = ssa.value(v).defining_op()?;
    let o = ssa.op(d);
    if let Some(x) = o.get::<llvm::AndOp>() {
        return (E::width_of(ssa.interners().legacy_type(x.res)) == Some(1)).then_some((true, x.lhs, x.rhs));
    }
    if let Some(x) = o.get::<llvm::OrOp>() {
        return (E::width_of(ssa.interners().legacy_type(x.res)) == Some(1)).then_some((false, x.lhs, x.rhs));
    }
    let s = o.get::<llvm::SelectOp>()?;
    if E::width_of(ssa.interners().legacy_type(s.res)) != Some(1) {
        return None;
    }
    match (bool_const(ssa, s.true_value), bool_const(ssa, s.false_value)) {
        (_, Some(false)) => Some((true, s.condition, s.true_value)),
        (Some(true), _) => Some((false, s.condition, s.false_value)),
        _ => None,
    }
}

/// 条件链的叶子：只用一次的 32 / 64 位整数比较；或 8 / 16 位的 eq / ne / 无符号比较，左边是读出的值（[`from_read`]：
/// `ldrb` / `ldrh` 已零扩展）、右边是常量——零扩展后按 32 位比与按位宽比结果相同（同 LLVM 对 `ldrb` 出的字节
/// `cmp w8, #34; ccmp w8, w9, …`；deflate compress_inner 的"读出的字节 与 64 位条件"之与原来进不了链、也拆不了，退成
/// cset + and + cbz）
fn chain_leaf<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<IntCmp> {
    use ICmpPredicate as P;
    let ssa = rw.ssa();
    if ssa.value(v).uses().len() != 1 {
        return None;
    }
    let c = int_compare(ssa, ssa.value(v).defining_op()?)?;
    match E::width_of(ssa.value(c.lhs).ty()) {
        Some(32 | 64) => Some(c),
        Some(w @ (8 | 16)) => (matches!(c.predicate, P::Eq | P::Ne | P::Ult | P::Ule | P::Ugt | P::Uge)
            && E::HighBits::anyext(w)
            && from_read::<E>(rw, c.lhs)
            && mlirformat::ConstQuery::const_int(ssa, c.rhs).is_some())
        .then_some(c),
        _ => None,
    }
}

/// `v` 是条件链（节点只给上一层用，每层至少一边是叶子，最多 `depth` 层）：要几条条件比较
fn chain_len<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId, depth: u32) -> Option<u32> {
    let (_, x, y) = logic_of::<E>(rw, v)?;
    let leaf = |u: ValueId| chain_leaf::<E>(rw, u).is_some();
    let t = if leaf(y) { x } else if leaf(x) { y } else { return None };
    if leaf(t) {
        return Some(1);
    }
    if depth <= 1 || rw.ssa().value(t).uses().len() != 1 {
        return None;
    }
    Some(chain_len::<E>(rw, t, depth - 1)? + 1)
}

/// `v` 是只给 `cond_br` 当条件的条件链的根（同 LLVM AArch64 的 conjunction tree：`cmp` + `ccmp` 链直接给标志，中间的
/// `i1` 不物化）
pub(crate) fn chain_root<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    if !E::FEATURES.ccmp {
        return false;
    }
    let ssa = rw.ssa();
    let [u] = ssa.value(v).uses() else { return false };
    let o = ssa.op(u.op);
    cond_branch_condition(ssa, u.op) == Some(v) && o.operands().iter().filter(|&&x| x == v).count() == 1 && chain_len::<E>(rw, v, 3).is_some()
}

/// `v` 是读出的值（经至多 4 层 zext / sext / trunc）：还没选的 `llvm.load`，或已经选成目标指令的读——选指令自上而下，读
/// 多半在比较之前就选了（`ldrb` / `lbu` / `movzx`……），按方言声明的访存事实认，非空且只读不写的就是读
fn from_read<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    let ssa = rw.ssa();
    let mut w = v;
    for _ in 0..4 {
        let Some(d) = ssa.value(w).defining_op() else { return false };
        let o = ssa.op(d);
        if o.is::<llvm::LoadOp>() {
            return true;
        }
        // 已选的值给还没选的 llvm op 用时隔着一层转换（`w` 寄存器 → `i8`）：穿过去看它的来源
        if let Some(c) = o.get::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [x] = c.inputs[..]
        {
            w = x;
            continue;
        }
        if o.data().dialect() != "llvm" {
            return rw.dialects().mem_access(rw.ctx(), ssa, d).is_some_and(|acc| !acc.is_empty() && acc.iter().all(|a| a.kind == mlirformat::AccessKind::Read));
        }
        w = if let Some(z) = o.get::<llvm::ZExtOp>() {
            z.arg
        } else if let Some(z) = o.get::<llvm::SExtOp>() {
            z.arg
        } else if let Some(z) = o.get::<llvm::TruncOp>() {
            z.arg
        } else {
            return false;
        };
    }
    false
}

/// 照 LLVM 拆成两次跳转的条件（SelectionDAGBuilder::visitBr 的 FindMergedConditions，AArch64
/// `getJumpConditionMergingParams` 决定拆不拆；笔记 ~/.cache/mliruno-share/llvm-study/backend-ccmp.md）：`v` 只给一个 `cond_br`
/// 当条件，是两个整数比较的与 / 或（比较各只用这一次），且 LLVM 会拆——两个比较都比读出来的值（经 zext / sext / trunc 到
/// `load`：合成一条跳转要把读出的值留在寄存器里一直到那条跳转），或两个都能单独成 `cbz` / `cbnz` / `tbz` / `tbnz`
/// （`eq / ne x, 0`、`slt x, 0`、`sgt x, -1`）。给（是与, 先判的, 后判的）。其余的与 / 或照旧走 [`chain_root`]（cmp + ccmp）
pub(crate) fn split_root<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<(bool, ValueId, ValueId)> {
    let ssa = rw.ssa();
    let [u] = ssa.value(v).uses() else { return None };
    if cond_branch_condition(ssa, u.op) != Some(v) || ssa.op(u.op).operands().iter().filter(|&&x| x == v).count() != 1 {
        return None;
    }
    let (and, x, y) = logic_of::<E>(rw, v)?;
    let leaf = |c: ValueId| -> Option<IntCmp> {
        if ssa.value(c).uses().len() != 1 {
            return None;
        }
        let k = int_compare(ssa, ssa.value(c).defining_op()?)?;
        E::width_of(ssa.value(k.lhs).ty())?;
        Some(k)
    };
    let (cx, cy) = (leaf(x)?, leaf(y)?);
    let loaded = |c: &IntCmp| from_read::<E>(rw, c.lhs) || from_read::<E>(rw, c.rhs);
    let fused = |c: &IntCmp| {
        let k = |v: ValueId| mlirformat::ConstQuery::const_int(rw.ssa(), v).and_then(|a| a.as_i64());
        match c.predicate {
            ICmpPredicate::Eq | ICmpPredicate::Ne => k(c.rhs) == Some(0) || k(c.lhs) == Some(0),
            ICmpPredicate::Slt => k(c.rhs) == Some(0),
            ICmpPredicate::Sgt => k(c.rhs) == Some(-1),
            _ => false,
        }
    };
    ((loaded(&cx) && loaded(&cy)) || (fused(&cx) && fused(&cy))).then_some((and, x, y))
}

/// `op`（比较或链节点）在某条条件链里：留给链根的 `cond_br`
fn in_chain<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    let ssa = rw.ssa();
    let &[mut v] = ssa.op(op).results() else { return false };
    for _ in 0..4 {
        // 链根自己（它的使用者是 `cond_br`，没有结果，不能再往上走）
        if logic_of::<E>(rw, v).is_some() && (split_root::<E>(rw, v).is_some() || chain_root::<E>(rw, v)) {
            return true;
        }
        let [u] = ssa.value(v).uses() else { return false };
        let &[r] = ssa.op(u.op).results() else { return false };
        if logic_of::<E>(rw, r).is_none_or(|(_, x, y)| x != v && y != v) {
            return false;
        }
        v = r;
    }
    false
}

/// 条件链出指令：第一个叶子 `cmp`，之后每个叶子一条 `ccmp`（与：前面成立才比，不成立时让它不成立；或：前面不成立才比，
/// 成立时让它成立）；给（标志, 条件码）
pub(crate) fn emit_chain<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, v: ValueId) -> Option<(E::Flags, u8)> {
    if let Some(c) = chain_leaf::<E>(e.rw(), v) {
        return icmp(e, &c);
    }
    let (and, x, y) = logic_of::<E>(e.rw(), v)?;
    let (t, l) = if chain_leaf::<E>(e.rw(), y).is_some() { (x, y) } else { (y, x) };
    let (flags, c) = emit_chain(e, t)?;
    let lc = chain_leaf::<E>(e.rw(), l)?;
    let w = E::width_of(e.rw().ssa().value(lc.lhs).ty())?;
    let mut a = e.get(lc.lhs)?;
    // 窄叶子（[`chain_leaf`]）：零扩展到 32 位比（读出时多半已零扩展，否则补一条），常量按位宽截断
    let narrow = w < 32;
    if narrow && !e.zero_extended(a, w) {
        a = e.zext(a, w);
    }
    let cond = int_cond::<E>(lc.predicate, if narrow { 32 } else { w });
    let b = match e.const_int(lc.rhs) {
        Some(k) if narrow => Ok(k & ((1i64 << w) - 1)),
        Some(k) => Ok(k),
        None => Err(e.get(lc.rhs)?),
    };
    let f = e.ccmp(a, b, w == 64, flags, if and { c } else { c ^ 1 }, cond, !and)?;
    Some((f, cond))
}

/// 条件链出完指令后删掉（节点、叶子都没人用了）
pub(crate) fn erase_chain<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, v: ValueId) {
    // 同一个叶子可能在链里出现两次（多处使用的叶子，[`chain_leaf`]）：第一次走到时已经删了
    if !e.rw().ssa().value(v).exists() {
        return;
    }
    let Some(d) = e.rw().ssa().value(v).defining_op() else { return };
    let ssa = e.rw().ssa();
    if ssa.op(d).results().iter().any(|&r| ssa.value(r).has_uses()) {
        return;
    }
    let kids = logic_of::<E>(e.rw(), v).map(|(_, x, y)| [x, y]);
    let leaf = int_compare(e.rw().ssa(), d).is_some();
    if kids.is_none() && !leaf {
        return;
    }
    e.rw().erase(d);
    for k in kids.into_iter().flatten() {
        erase_chain(e, k);
    }
}

/// `x` 是 `i1` 取反 `xor c, true`：`c`
pub(crate) fn not_of(rw: &Rewriter<'_, '_>, x: ValueId) -> Option<ValueId> {
    let ssa = rw.ssa();
    // 用的地方都要求另一边是比较的结果，本来就是 `i1`
    let n = ssa.value(x).defining::<llvm::XOrOp>()?;
    let is_true = |v: ValueId| {
        ssa.value(v).defining::<llvm::ConstantOp>().is_some_and(|c| match &c.value {
            mlircontext::Attribute::Bool(b) => *b,
            a @ mlircontext::Attribute::Int { .. } => a.as_bool().unwrap_or(false),
            _ => false,
        })
    };
    if is_true(n.rhs) {
        Some(n.lhs)
    } else if is_true(n.lhs) {
        Some(n.rhs)
    } else {
        None
    }
}

/// 取反 `n`（[`not_of`]）只给 `zext` 用（`same_block` 时都在 `blk` 块里）：取反不物化，每个 `zext` 跟前重发比较、按反过来的
/// 条件码 `cset`（归并时另一个指针按 `!is_less` 前进，同 LLVM 的 `cinc`）
fn not_to_zext(rw: &Rewriter<'_, '_>, n: ValueId, blk: Option<mlircontext::BlockId>, same_block: bool) -> bool {
    let ssa = rw.ssa();
    let uses = ssa.value(n).uses();
    !uses.is_empty()
        && uses.iter().all(|u| {
            let o = ssa.op(u.op);
            o.get::<llvm::ZExtOp>().is_some_and(|z| z.arg == n) && (!same_block || o.parent_block() == blk)
        })
}

/// `v` 由与 `like` 同块、只用一次的 `llvm.mul` 定义
fn single_mul(rw: &Rewriter<'_, '_>, v: ValueId, like: OpId) -> bool {
    let ssa = rw.ssa();
    ssa.value(v).uses().len() == 1
        && ssa.value(v).defining_op().is_some_and(|d| ssa.op(d).is::<llvm::MulOp>() && ssa.op(d).parent_block() == ssa.op(like).parent_block())
}

/// 乘法 `mul` 只被一个 add / sub 用、合成乘加时给出那个 add / sub。`same_block` 只在乘法那边决定留不留时要：留下之后
/// 中间拆块的 op（riscv 的分支式 select）可能把 add 挪到别的块，这时 add 照样要合成，不然乘法没人转
fn fused_mul(rw: &Rewriter<'_, '_>, mul: OpId, same_block: bool) -> Option<OpId> {
    let ssa = rw.ssa();
    let &[res] = ssa.op(mul).results() else { return None };
    let [u] = ssa.value(res).uses() else { return None };
    let user = ssa.op(u.op);
    if same_block && user.parent_block() != ssa.op(mul).parent_block() {
        return None;
    }
    let ok = match (user.get::<llvm::AddOp>(), user.get::<llvm::SubOp>()) {
        // add 只合成一个乘法（先看右边）：两边都是可合成的乘法时左边的照常选，否则它一直让出、add 又取不到它的值
        (Some(a), _) => a.lhs != a.rhs && (a.rhs == res || !single_mul(rw, a.rhs, mul)),
        (_, Some(s)) => s.rhs == res && s.lhs != res,
        _ => false,
    };
    ok.then_some(u.op)
}

/// 整数二元运算这一类 op（`llvm.add` … `llvm.urem`）的共有语义：每个 op 只给自己的指令（寄存器形式、立即数形式、`i1`、`i128`）
/// 与两个特性常量，补符号扩展 / 先零扩展的约定在 [`int_op`] 里写一次；只属于某个 op 的合成（乘加、`umull`）在它的 [`IntBinary::fuse`]
pub(super) trait IntBinary<'a>: mlircontext::Op<'a> {
    /// 窄整数的结果要补符号扩展：回绕的（加、减、乘、左移）与无符号的（无符号除余、逻辑右移）
    const EXTEND: bool;
    /// 窄整数先零扩展左边（无符号除余、逻辑右移）
    const ZEXT_LHS: bool = false;
    /// 窄整数先零扩展右边（无符号除余）
    const ZEXT_RHS: bool = false;
    /// 高位不定义的约定下（[`HighBits::ANYEXT`]）比 32 位窄时先符号扩展左边（算术右移、有符号除余）
    const SEXT_LHS: bool = false;
    /// 同上，右边（有符号除余）
    const SEXT_RHS: bool = false;

    fn operands(&self) -> (ValueId, ValueId);
    /// 寄存器形式的一条指令（64 位）
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId;
    /// `i1`（0 / 1）的运算
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId;
    /// 右边是常量 `c` 时的立即数形式（`w` 位；`ext`：回绕后要补符号扩展）；放不进立即数为 `None`
    fn imm<'s, E: ISel<'s, 'a>>(_: &mut E, _: ValueId, _: i64, _: u32, _: bool) -> Option<ValueId> {
        None
    }
    /// `i128`（拆成两半，见 `wide.rs`）；结果不是 `i128` 时返回 `false`、不改 IR
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's;
    /// 只属于这个 op 的合成（`w` 位，`loose`：高位不定义的约定下不补符号扩展）：`Some(结果)` 时不走通用展开
    fn fuse<'s, E: ISel<'s, 'a>>(&self, _: &mut E, _: OpId, _: u32, _: bool) -> Option<bool>
    where
        'a: 's,
    {
        None
    }
}

/// 比较 `w` 位的 `lhs`、`rhs`（转换前的值；右边是放得进立即数的常量时用立即数），返回标志。高位不定义的约定下
/// 32 位用 32 位比较，更窄的目标有窄比较时直接比（[`ISel::cmp_narrow`]），否则先两边符号扩展（有符号、无符号的次序都保持）再比
pub(crate) fn cmp_int<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, w: u32, lhs: ValueId, rhs: ValueId) -> Option<E::Flags> {
    let ax = E::HighBits::anyext(w);
    let a = e.get(lhs)?;
    if ax && w < 32 {
        let b = match e.const_int(rhs) {
            Some(k) => Err(k),
            None => Ok(e.get(rhs)?),
        };
        if let Some(f) = e.cmp_narrow(a, b, w) {
            return Some(f);
        }
    }
    // 试验开关（验证中，默认关）：已经符号扩展过的（`ldrsh`、`sxth` 出来的）不再扩展
    let ldrs = e.exp().ldrs;
    let a = if ax && w < 32 && !(ldrs && e.sign_extended(a, w)) { e.sext(a, w) } else { a };
    // 移位的 12 位立即数（见 [`Features::cmp_lsl12`]；原试验开关 MLIRUNO_EXP_CMPLSL 转默认）
    let lsl12 = |k: i64| E::FEATURES.cmp_lsl12 && k != 0 && k.unsigned_abs() & 0xfff == 0 && k.unsigned_abs() >> 12 < 4096;
    let b = match e.const_int(rhs).filter(|&k| E::imm_arith(k) || lsl12(k)) {
        Some(k) => Ok(k),
        None => {
            let b = e.get(rhs)?;
            Err(if ax && w < 32 && !(ldrs && e.sign_extended(b, w)) { e.sext(b, w) } else { b })
        }
    };
    let flags = match (ax, b) {
        (true, Ok(k)) => e.w32().cmp_imm(a, k),
        (true, Err(b)) => e.w32().cmp(a, b),
        (false, Ok(k)) => e.cmp_imm(a, k),
        (false, Err(b)) => e.cmp(a, b),
    };
    Some(flags)
}

/// `ext` 时把 `r` 按 `w` 位补符号扩展
fn ext<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, r: ValueId, w: u32, ext: bool) -> ValueId {
    if ext { e.sext(r, w) } else { r }
}

/// 常量移位量 `c` 在 `w` 位里的值（越界为 `None`，走寄存器形式）
fn shamt(c: i64, w: u32) -> Option<u8> {
    u8::try_from(c).ok().filter(|&s| u32::from(s) < w)
}

/// 整数二元运算的 [`Select`]：`i128` → 合成 → `i1` / 立即数 / 寄存器形式
impl<'a, O: IntBinary<'a>> Select<'a> for O {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let (lhs, rhs) = self.operands();
        if O::wide(e, op, lhs, rhs) {
            return true;
        }
        let Some(w) = E::width_of(e.rw().ssa().value(lhs).ty()) else { return false };
        let loose = E::HighBits::anyext(w);
        if w > 1
            && let Some(done) = self.fuse(e, op, w, loose)
        {
            return done;
        }
        // 只当条件用的比较取反、只给 `zext` 用（[`not_to_zext`]）：留给 `zext`。不带使用者数的下限：比较那边已经决定推迟，
        // 前面的 `zext` 做完后取反可能是它剩下的唯一使用者
        if w == 1 {
            let rw = &*e.rw();
            let res = rw.ssa().op(op).result(0);
            // 条件链的节点：留给链根的 `cond_br`
            if in_chain::<E>(rw, op) {
                return false;
            }
            if let Some(c) = not_of(rw, res)
                && let Some(d) = rw.ssa().value(c).defining_op()
                && flag_users::<E>(rw, d, false)
            {
                return false;
            }
        }
        let (Some(a), Some(b)) = (e.get(lhs), e.get(rhs)) else { return false };
        let imm = e.const_int(rhs);
        // 试验开关（验证中，默认关，MLIRUNO_EXP_BOOLIMM）：i1 的与 / 或 / 异或常量（取反 `xor c, true`）用立即数形式
        // （寄存器里的 i1 是 0 / 1，常量按 `& 1` 取），不先把常量 `mov` 进寄存器（regex search 的 `mov #1; eor x, x, x10`）
        let logic = {
            let o = e.rw().ssa().op(op);
            o.is::<llvm::AndOp>() || o.is::<llvm::OrOp>() || o.is::<llvm::XOrOp>()
        };
        let bimm = if w == 1 && e.exp().boolimm && logic { imm.map(|c| c & 1).filter(|&c| c != 0) } else { None };
        let r = if let Some(c) = bimm
            && let Some(r) = O::imm(e, a, c, w, loose)
        {
            r
        } else if w == 1 {
            O::bool_op(e, a, b)
        } else {
            int_op::<O, E>(e, w, a, b, imm, loose)
        };
        e.replace(op, &[r]);
        true
    }
}

/// `w` 位（2..=64）整数的运算：立即数形式，否则按约定零扩展操作数、寄存器形式、补符号扩展
fn int_op<'s, 'a: 's, O: IntBinary<'a>, E: ISel<'s, 'a>>(e: &mut E, w: u32, a: ValueId, b: ValueId, imm: Option<i64>, loose: bool) -> ValueId {
    let small = w < E::XLEN;
    let ax = E::HighBits::anyext(w);
    let ws = E::HighBits::w32_sext(w);
    let extend = small && !loose && !ax && !ws;
    // 高位不定义的约定：比 32 位窄的先按需扩展（立即数形式也用扩展后的），再用 32 位形式（[`ISel::w32`]）
    let narrow = ax && w < 32;
    let a = if narrow { pre_ext(e, a, w, O::ZEXT_LHS, O::SEXT_LHS) } else { a };
    let w32 = ax || ws;
    if let Some(c) = imm {
        let r = if w32 { O::imm(&mut e.w32(), a, c, w, extend) } else { O::imm(e, a, c, w, extend) };
        if let Some(r) = r {
            return r;
        }
    }
    let x = if small && !ax && !ws && O::ZEXT_LHS { e.zext(a, w) } else { a };
    let b = if narrow { pre_ext(&mut e.w32(), b, w, O::ZEXT_RHS, O::SEXT_RHS) } else { b };
    let y = if small && !ax && !ws && O::ZEXT_RHS { e.zext(b, w) } else { b };
    let r = if w32 { O::reg(&mut e.w32(), x, y) } else { O::reg(e, x, y) };
    // 有符号的除法、余数、算术右移与按位运算不会越出 w 位的约定
    if O::EXTEND { ext(e, r, w, extend) } else { r }
}

/// 高位不定义的约定下比 32 位窄的操作数按 `z`（零扩展）/ `s`（符号扩展）先扩展到 `w` 位以上
fn pre_ext<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, v: ValueId, w: u32, z: bool, s: bool) -> ValueId {
    match (z, s) {
        (true, _) => e.zext(v, w),
        (_, true) => e.sext(v, w),
        _ => v,
    }
}

/// 乘加合成的累加方式
#[derive(Clone, Copy)]
enum MulAcc {
    /// `x * y + c`
    Add,
    /// `c - x * y`
    Sub,
}

impl MulAcc {
    fn emit<'s, 'a, E: ISel<'s, 'a>>(self, e: &mut E, x: ValueId, y: ValueId, c: ValueId) -> ValueId {
        match self {
            Self::Add => e.mul_add(x, y, c),
            Self::Sub => e.mul_sub(x, y, c),
        }
    }
}

/// 加 / 减的乘加合成：`cand` 里第一个"只被这次加减用、同块"的乘法 `x * y` 与另一边 `c` 合成一条 `acc(x, y, c)`
fn mul_acc<'s, 'a: 's, E: ISel<'s, 'a>>(
    e: &mut E,
    op: OpId,
    (lhs, rhs): (ValueId, ValueId),
    cand: &[ValueId],
    w: u32,
    loose: bool,
    acc: MulAcc,
) -> Option<bool> {
    let rw = &*e.rw();
    let (v, d, x, y) = cand.iter().find_map(|&v| {
        let d = rw.ssa().value(v).defining_op()?;
        let m = rw.ssa().op(d).get::<llvm::MulOp>()?;
        (fused_mul(rw, d, false) == Some(op)).then_some((v, d, m.lhs, m.rhs))
    })?;
    let other = if v == rhs { lhs } else { rhs };
    let (Some(c), Some(x), Some(y)) = (e.get(other), e.get(x), e.get(y)) else { return Some(false) };
    let ws = E::HighBits::w32_sext(w);
    let r = if E::HighBits::anyext(w) || ws { acc.emit(&mut e.w32(), x, y, c) } else { acc.emit(e, x, y, c) };
    let r = ext(e, r, w, w < E::XLEN && !loose && !ws);
    e.replace(op, &[r]);
    e.rw().erase(d);
    Some(true)
}

// ---- 比较 ----

/// `icmp`：比较，返回（标志, 条件码）。值都按约定扩展到 64 位，直接 64 位比较
pub(crate) fn icmp<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, c: &IntCmp) -> Option<(E::Flags, u8)> {
    use ICmpPredicate as P;
    let w = value_width(e, c.lhs)?;
    // 与 0 比时无符号的 `>` / `<=` 就是 `!=` / `==`
    let zero = e.const_int(c.rhs) == Some(0);
    let pred = match c.predicate {
        P::Ugt if zero => P::Ne,
        P::Ule if zero => P::Eq,
        p => p,
    };
    // 与 0 比、只看 N / Z（V 为 0）的谓词：`and` 的结果直接给标志（`and; cmp #0` → `ands`）
    if matches!(pred, P::Eq | P::Ne | P::Slt | P::Sge | P::Sgt | P::Sle)
        && zero
        && (w == E::XLEN || (w == 32 && E::HighBits::anyext(32)))
        && let Some(a) = e.get(c.lhs)
        && let Some(f) = e.ands_zero(a, w)
    {
        return Some((f, int_cond::<E>(pred, w)));
    }
    // 窄整数（高位不定义的约定下）的 eq / ne：两边都已经零扩展（`ldrb` / `ldrh` 一类）时不用先符号扩展，常量按 w 位
    // 截断直接比（同 LLVM 的 `cmp w8, #0xff`，不是 `sxtb` + `cmn #1`）。无符号的大小比较同理：零扩展和符号扩展一样
    // 保序（`c >= '0'`、`c <= '9'` 一类）
    let unsigned = matches!(pred, P::Ult | P::Ule | P::Ugt | P::Uge);
    if (matches!(pred, P::Eq | P::Ne) || unsigned) && w < 32 && E::HighBits::anyext(w) {
        let mask = (1i64 << w) - 1;
        let a = e.get(c.lhs)?;
        if e.zero_extended(a, w) {
            let k = e.const_int(c.rhs).map(|k| k & mask);
            let flags = match k {
                Some(k) if E::imm_arith(k) => Some(e.w32().cmp_imm(a, k)),
                Some(_) => None,
                None => {
                    let b = e.get(c.rhs)?;
                    e.zero_extended(b, w).then(|| e.w32().cmp(a, b))
                }
            };
            if let Some(f) = flags {
                return Some((f, int_cond::<E>(pred, 32)));
            }
        }
    }
    // 窄整数的无符号比较，左边是零扩展的值减常量 `c`（`(b - c) <u k`，`b` 是 `ldrb` 读的字节），
    // 右边常量 `k <= 2^w - c` 时按 32 位直接比，不先 `sxtb`（`b >= c` 时两边是同一个数；`b < c` 时 32 位的差回绕得很大、
    // `w` 位的差 >= 2^w - c >= k，都不成立；同 LLVM 的 hex 解码 `sub w, w, #0x41; cmp w, #6`）
    // json 解析数字的 `(c - '0') <u 10`（deserialize 的 sxtb 6.74M 大半在这）；原试验开关 MLIRUNO_EXP_ZXSUB 转默认
    if matches!(pred, P::Ult | P::Uge)
        && w < 32
        && E::HighBits::anyext(w)
        && let Some(k) = e.const_int(c.rhs).map(|k| k & ((1i64 << w) - 1))
        && E::imm_arith(k)
        && let Some(a) = e.get(c.lhs)
        && let Some((b, d)) = e.minus_imm(a)
        && (1..(1i64 << w)).contains(&d)
        && k <= (1i64 << w) - d
        && e.zero_extended(b, w)
    {
        return Some((e.w32().cmp_imm(a, k), int_cond::<E>(pred, 32)));
    }
    // eq / ne 与非 0 常量 k 比，而同块里已经算了 `x - k`（`add x, -k` / `sub x, k`，循环计数的递减）：改成那个差与 0 比
    // （同 LLVM LSR 把出口条件改写成与 0 比，ICmpZero）。比旧值时旧值、新值在回边上同时活着，多一条拷贝和一个跳转块
    // （riscv kern::ops::f32ops `addi a1, t2, -4; li a2, 4; bne t2, a2`，回边 `mv t2, a1; j`）
    if matches!(pred, P::Eq | P::Ne)
        && w == E::XLEN
        && let Some(k) = e.const_int(c.rhs).filter(|&k| k != 0)
        && let Some(a) = minus_const(e, c, k, w)
    {
        return Some((e.test(a), int_cond::<E>(pred, w)));
    }
    let flags = cmp_int(e, w, c.lhs, c.rhs)?;
    Some((flags, int_cond::<E>(c.predicate, w)))
}

/// 比较 `c`（`x` 与常量 `k`，`w` 位）同块里的 `x - k` 在寄存器里的值：还没转换的 `llvm.add x, -k` / `llvm.sub x, k`，或已经选成
/// 目标指令的（[`ISel::minus_imm`]：`add` 在比较之前时多半已经转换了，原值的用处换成了类型转换）。差要在比较之前，或者比较只给
/// 同块的条件跳转用（标志在跳转处算），保证差在用的地方已经有了
fn minus_const<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, c: &IntCmp, k: i64, w: u32) -> Option<ValueId> {
    let ssa = e.ir();
    let x = c.lhs;
    let cmp = ssa.value(x).uses().iter().map(|u| u.op).find(|&o| ssa.op(o).get::<llvm::ICmpOp>().is_some_and(|i| i.lhs == x && i.rhs == c.rhs))?;
    let b = ssa.op(cmp).parent_block()?;
    let r = ssa.op(cmp).result(0);
    let at_branch = matches!(ssa.value(r).uses(), [u] if ssa.op(u.op).parent_block() == Some(b) && cond_branch_condition(ssa, u.op) == Some(r));
    let neg = crate::passes::normalize(k.wrapping_neg(), w);
    let before = |ssa: &mlirformat::SsaCfg<'a>, o: OpId| {
        ssa.op(o).parent_block() == Some(b) && (at_branch || ssa.block(b).ops().position(|p| p == o) < ssa.block(b).ops().position(|p| p == cmp))
    };
    let llvm_d = ssa.value(x).uses().iter().map(|u| u.op).find(|&o| {
        before(ssa, o)
            && (ssa.op(o).get::<llvm::AddOp>().is_some_and(|a| a.lhs == x && e.const_int(a.rhs) == Some(neg) || a.rhs == x && e.const_int(a.lhs) == Some(neg))
                || ssa.op(o).get::<llvm::SubOp>().is_some_and(|s| s.lhs == x && e.const_int(s.rhs) == Some(k)))
    });
    if let Some(d) = llvm_d {
        let d = ssa.op(d).result(0);
        return e.get(d);
    }
    // 已转换：x 在寄存器里的值的用处里找 `x - k`
    let a = e.get(x)?;
    let ssa = e.ir();
    ssa.value(a)
        .uses()
        .iter()
        .map(|u| u.op)
        .filter(|&o| before(ssa, o))
        .flat_map(|o| ssa.op(o).results().iter().copied())
        .find(|&v| e.minus_imm(v) == Some((a, k)))
}

/// `icmp` / `fcmp` 的结果只给一个 `cond_br` 当条件时，返回那个 `cond_br`。不要求同块：比较只有这一个使用者，
/// 操作数支配比较、比较支配跳转，在跳转处直接比是对的（同 LLVM CodeGenPrepare 把比较下沉到使用它的块）
pub(crate) fn fused_into_branch<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, cmp: OpId) -> Option<OpId> {
    let ssa = rw.ssa();
    let v = ssa.op(cmp).result(0);
    let [u] = ssa.value(v).uses() else { return None };
    // 两倍寄存器宽的比较在 `wide.rs` 里单独做
    if int_compare(ssa, cmp).is_some_and(|c| wide_of::<E>(ssa.value(c.lhs).ty())) {
        return None;
    }
    let user = u.op;
    (cond_branch_condition(ssa, user) == Some(v)).then_some(user)
}

/// 整数比较 `cmp` 只被同一块里的一个整数 / 指针 `llvm.select` 当条件用一次：返回那个 select（比较与条件选择合成，
/// 不先把比较结果物化成 0 / 1 再比一次，同 LLVM 的 `cmp` + `csel`）。`same_block` 只在比较那边决定留不留时要：
/// 留下之后 select 可能已被前面拆块的 op（riscv 的分支式 select）挪到别的块，这时 select 照样要合成，不然比较没人转
fn fused_into_select<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, cmp: OpId, same_block: bool) -> Option<OpId> {
    let ssa = rw.ssa();
    let c = int_compare(ssa, cmp)?;
    if wide_of::<E>(ssa.value(c.lhs).ty()) {
        return None;
    }
    let v = ssa.op(cmp).result(0);
    let [u] = ssa.value(v).uses() else { return None };
    let s = choice(ssa, u.op)?;
    (s.condition == v && s.true_value != v && s.false_value != v && E::width_of(&s.res).is_some() && (!same_block || ssa.op(u.op).parent_block() == ssa.op(cmp).parent_block())).then_some(u.op)
}

/// （原试验开关 MLIRUNO_EXP_FSELFUSE 转默认）整数比较只被同一块里的一个浮点 select 当条件用一次：留给 select
/// （[`fselect`](super::float::fselect) 在跟前重发比较、`fcsel` 读标志）。原来只认整数 / 指针结果的 select
/// （[`fused_into_select`]），浮点的只在比较有两个以上使用者时（[`flag_users`]）才合成，单用的先 `cset` 再
/// `cmp`（libm log1p 的 `cmp; cset; cmp; fcsel` → `cmp; fcsel`，同 LLVM）
fn fused_into_fselect<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, cmp: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(c) = int_compare(ssa, cmp) else { return false };
    if wide_of::<E>(ssa.value(c.lhs).ty()) {
        return false;
    }
    let v = ssa.op(cmp).result(0);
    let [u] = ssa.value(v).uses() else { return false };
    choice(ssa, u.op).is_some_and(|s| s.condition == v && s.true_value != v && s.false_value != v && FpWidth::of(&s.res).is_some() && ssa.op(u.op).parent_block() == ssa.op(cmp).parent_block())
}

/// 比较 `cmp`（icmp，或只要一个条件码的 fcmp）只当条件用：每个使用者都是 select（整数 / 指针 / 浮点结果）或 `cond_br`
/// 的条件，且（`same_block` 时，比较那边决定留不留）都在比较所在的块。这时比较不物化成 0 / 1，每个使用者在自己跟前
/// 重发比较、直接读标志（同 LLVM 的 `fcmp; cinc; fcsel`，不 `cset` 再 `cmp`）。icmp 只有一个使用者时走
/// [`fused_into_select`] / [`fused_into_branch`]
pub(crate) fn flag_users<'s, 'a: 's, E: ISel<'s, 'a>>(rw: &Rewriter<'_, '_>, cmp: OpId, same_block: bool) -> bool {
    let ssa = rw.ssa();
    let op = ssa.op(cmp);
    let min = match (int_compare(ssa, cmp), op.get::<llvm::FCmpOp>()) {
        (Some(c), _) if !wide_of::<E>(ssa.value(c.lhs).ty()) => 2,
        (_, Some(c)) if E::fcond(c.predicate).is_some_and(|f| f.second.is_none()) => 1,
        _ => return false,
    };
    let v = op.result(0);
    let uses = ssa.value(v).uses();
    // 使用者数的下限只在比较那边决定留不留时要：前面的使用者做完就不再是使用者，剩下的照样要合成，不然比较没人转
    let min = if same_block { min } else { 1 };
    uses.len() >= min
        && uses.iter().all(|u| {
            let o = ssa.op(u.op);
            let here = !same_block || o.parent_block() == op.parent_block();
            let sel = choice(ssa, u.op).is_some_and(|s| s.condition == v && s.true_value != v && s.false_value != v && (E::width_of(&s.res).is_some() || FpWidth::of(&s.res).is_some()));
            let br = cond_branch_condition(ssa, u.op) == Some(v) && o.operands().iter().filter(|&&x| x == v).count() == 1;
            // `zext` 成 0 / 1（如归并时指针按比较前进）：在它跟前重发比较、`cset`；取反再 `zext` 同样（[`not_to_zext`]）
            let zx = o.get::<llvm::ZExtOp>().is_some_and(|z| z.arg == v);
            let nz = int_compare(ssa, cmp).is_some() && o.results().len() == 1 && not_of(rw, o.result(0)) == Some(v) && not_to_zext(rw, o.result(0), op.parent_block(), same_block);
            here && (sel || br || zx || nz)
        })
}

/// [`flag_users`] 的比较在使用者跟前重发：（标志，条件码）
pub(crate) fn cond_flags<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, cmp: OpId) -> Option<(E::Flags, u8)> {
    let (ic, fc) = {
        let ssa = e.rw().ssa();
        (int_compare(ssa, cmp), ssa.op(cmp).get::<llvm::FCmpOp>())
    };
    if let Some(c) = ic {
        return icmp(e, &c);
    }
    let c = fc?;
    let (cond, swap) = fcmp_single::<E>(c.predicate)?;
    Some((fcmp_flags(e, &c, swap)?, cond))
}

/// 比较没人用了才删（[`flag_users`] 的最后一个使用者做完时）
pub(crate) fn erase_if_dead<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, cmp: OpId) {
    let ssa = e.rw().ssa();
    if !ssa.op(cmp).results().iter().any(|&v| ssa.value(v).has_uses()) {
        e.rw().erase(cmp);
    }
}

/// `llvm::ICmpOp`（`i128`）
fn wide_icmp<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ICmpOp) -> bool {
    if !wide_of::<E>(e.rw().ssa().value(r.lhs).ty()) {
        return false;
    }
    let Some(v) = wide::compare(e, r.predicate, r.lhs, r.rhs) else { return false };
    e.replace(op, &[v]);
    true
}

/// llvm.icmp：只被同一块里的 `cond_br` 用一次时不在这里转，留给 `cond_br` 合成比较 + 条件跳转
impl<'a> Select<'a> for llvm::ICmpOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_icmp(e, op, self) {
            return true;
        }
        let r = self;
        let rw = &*e.rw();
        if fused_into_branch::<E>(rw, op).is_some() || fused_into_select::<E>(rw, op, true).is_some() || fused_into_fselect::<E>(rw, op) || flag_users::<E>(rw, op, true) || in_chain::<E>(rw, op) {
            return false;
        }
        let Some((flags, cond)) = icmp(e, &r.int_cmp()) else { return false };
        let v = e.setcc(flags, cond);
        e.replace(op, &[v]);
        true
    }
}

fn select<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, r: &llvm::SelectOp) -> Option<ValueId> {
    let w = E::width_of(e.ir().interners().legacy_type(r.res))?;
    let (c, a, b) = (e.get(r.condition)?, e.get(r.true_value)?, e.get(r.false_value)?);
    let flags = e.test(c);
    let v = if E::HighBits::anyext(w) { e.w32().select(flags, E::NE, a, b) } else { e.select(flags, E::NE, a, b) };
    Some(v)
}

/// `o` 是某条夹紧链（见 [`saturating_cast`]）里外层 select 以外的部分：内两层 select、三个 fcmp、转换，且都只被链里用。
/// 这些要等外层 select 认过链之后再转（选指令的第 1 轮倒着做、没人用就删），不然先转掉的比较 / select 让外层认不出链
pub(crate) fn saturating_inner(ssa: &mlirformat::SsaCfg<'_>, o: OpId) -> bool {
    let single_user = |v: ValueId| match ssa.value(v).uses() {
        [u] => Some(u.op),
        _ => None,
    };
    let res = |x: OpId| ssa.op(x).results().first().copied();
    // 从 `o` 往上最多三层单用户的 select，逐个当外层试
    // 比较、转换从它唯一的使用者（select）开始
    let mut s = if ssa.op(o).is::<llvm::SelectOp>() { Some(o) } else { res(o).and_then(single_user) };
    for _ in 0..3 {
        let Some(t) = s else { return false };
        let Some(outer) = ssa.op(t).get::<llvm::SelectOp>() else { return false };
        if t != o
            && saturating_cast(ssa, &outer).is_some()
            && let Some(s2) = ssa.value(outer.false_value).defining_op()
            && let Some(m) = ssa.op(s2).get::<llvm::SelectOp>()
            && let Some(s1) = ssa.value(m.false_value).defining_op()
            && let Some(n) = ssa.op(s1).get::<llvm::SelectOp>()
        {
            // 转换本身也等：先转掉的话内层 select 读到的已是机器指令，外层认不出链（外层用 `get` 接上它，第 1 轮再转）
            let conv = ssa.value(n.false_value).defining_op();
            let parts = [Some(s2), Some(s1), ssa.value(outer.condition).defining_op(), ssa.value(m.condition).defining_op(), ssa.value(n.condition).defining_op(), conv];
            let only_chain = parts.iter().flatten().all(|&p| res(p).and_then(single_user).is_some());
            return only_chain && parts.contains(&Some(o));
        }
        s = res(t).and_then(single_user);
    }
    false
}

/// llvm.select：整数、指针为 `c` 与 0 比较 + 条件选择；浮点转 [`fselect`]
/// 后端为 Rust `as`（浮点转整数）生成的夹紧链的最外一层：
/// `select(uno x x, 0, select(oge x hi, MAX, select(olt x lo, MIN, fptosi/fptoui x)))`，结果 32 / 64 位，
/// 界限是有符号 `∓2^(w-1)` / 无符号 `0、2^w`、MIN / MAX 是该类型的极值——是时给出转换的结果
/// `v` 是前端 / 向量化的铺满（`shufflevector (insertelement _, s, k), _, [k, k, …]`，不定的道随它）时的标量 `s`
pub(crate) fn splat_scalar(ssa: &mlirformat::SsaCfg<'_>, v: ValueId) -> Option<ValueId> {
    use crate::consts::ConstQuery;
    let sh = ssa.value(v).defining::<llvm::ShuffleVectorOp>()?;
    let mlircontext::Attribute::DenseArray { values, .. } = &sh.mask else { return None };
    let ks: Vec<i64> = values.to_vec();
    let &k = ks.iter().find(|&&k| k >= 0)?;
    if ks.iter().any(|&x| x >= 0 && x != k) {
        return None;
    }
    let ins = ssa.value(sh.v1).defining::<llvm::InsertElementOp>()?;
    (ssa.const_int(ins.position).and_then(|p| p.as_i64()) == Some(k)).then_some(ins.value)
}

/// 向量的（循环向量化出的同一条链，各道一样）也认：界限与极值是铺满的常量；只认浮点与整数道同宽的（`fcvtz* .4s / .2d`
/// 本身饱和；变窄的要先转再 `xtn` 截断，截断不饱和）
pub(crate) fn saturating_cast(ssa: &mlirformat::SsaCfg<'_>, outer: &llvm::SelectOp) -> Option<ValueId> {
    use crate::consts::ConstQuery;
    use llvm::FCmpPredicate as F;
    let w = match *ssa.interners().legacy_type(outer.res).element_type() {
        mlircontext::Type::Integer { width: w @ (32 | 64), .. } => w,
        _ => return None,
    };
    let fcmp = |v: ValueId, p: F| ssa.value(v).defining::<llvm::FCmpOp>().filter(|c| c.predicate == p);
    let int = |v: ValueId| {
        let v = splat_scalar(ssa, v).unwrap_or(v);
        ssa.const_int(v).or_else(|| mlircontext::Const::try_from(&ssa.const_attr(v)?).ok()?.splat_value()?.int())
    };
    // f32 常量的十进制字面量（`4.2949673E+9`）按 f64 读出来要舍入回 f32 才是它的值（2^32）
    let flt = |v: ValueId| {
        let v = splat_scalar(ssa, v).unwrap_or(v);
        let x = mlircontext::Const::try_from(&ssa.const_attr(v)?).ok()?.as_float().map(mlircontext::ApFloat::to_f64)?;
        Some(if FpWidth::of(ssa.value(v).ty().element_type()) == Some(FpWidth::F32) { f64::from(x as f32) } else { x })
    };
    // NaN → 0
    let nan = fcmp(outer.condition, F::Uno)?;
    let x = nan.lhs;
    if nan.rhs != x || !int(outer.true_value)?.is_zero() {
        return None;
    }
    let s2 = ssa.value(outer.false_value).defining::<llvm::SelectOp>()?;
    let over = fcmp(s2.condition, F::Oge)?;
    let s1 = ssa.value(s2.false_value).defining::<llvm::SelectOp>()?;
    let under = fcmp(s1.condition, F::Olt)?;
    if over.lhs != x || under.lhs != x {
        return None;
    }
    let (kmax, kmin) = (int(s2.true_value)?, int(s1.true_value)?);
    let (hi, lo) = (flt(over.rhs)?, flt(under.rhs)?);
    let two = |e: u32| 2f64.powi(e as i32);
    let conv = s1.false_value;
    // 向量：浮点道与整数道同宽（`element_count` 对标量也给 Some(1)，按有没有形状分：标量 f64 → i32 照常认）
    if ssa.value(x).ty().shape().is_some() && FpWidth::of(ssa.value(x).ty().element_type()).map(|f| if f == FpWidth::F64 { 64 } else { 32 }) != Some(w) {
        return None;
    }
    let d = ssa.value(conv).defining_op()?;
    let op = ssa.op(d);
    let ok = if let Some(c) = op.get::<llvm::FPToSIOp>() {
        c.arg == x && lo == -two(w - 1) && hi == two(w - 1) && kmin.is_signed_min() && kmax == mlircontext::ApInt::signed_max(w)
    } else if let Some(c) = op.get::<llvm::FPToUIOp>() {
        c.arg == x && lo == 0.0 && hi == two(w) && kmin.is_zero() && kmax.is_all_ones()
    } else {
        false
    };
    ok.then_some(conv)
}

/// `llvm::SelectOp`（`i128`）
fn wide_select<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SelectOp) -> bool {
    if !wide_of::<E>(e.ir().interners().legacy_type(r.res)) {
        return false;
    }
    let Some((lo, hi)) = wide::halves(e, r) else { return false };
    wide::done(e, op, lo, hi)
}

impl<'a> Select<'a> for llvm::SelectOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_select(e, op, self) {
            return true;
        }
        let r = self;
        // 条件链的节点（`select x, y, false` 一类）：留给链根的 `cond_br`
        if in_chain::<E>(e.rw(), op) {
            return false;
        }
        if E::FEATURES.saturating_fcvt {
            if let Some(conv) = saturating_cast(e.rw().ssa(), r) {
                let Some(v) = e.get(conv) else { return false };
                e.replace(op, &[v]);
                return true;
            }
        }
        if FpWidth::of(e.ir().interners().legacy_type(r.res)).is_some() {
            return fselect(e, op, r);
        }
        let rw = &*e.rw();
        let fused = rw.ssa().value(r.condition).defining_op().filter(|&d| fused_into_select::<E>(rw, d, false) == Some(op));
        if let Some(d) = fused {
            let Some(c) = int_compare(e.rw().ssa(), d) else { return false };
            // 两个值先取好（不改标志），比较紧挨着条件选择
            let (Some(a), Some(b)) = (e.get(r.true_value), e.get(r.false_value)) else { return false };
            let Some((flags, cond)) = icmp(e, &c) else { return false };
            let v = if E::width_of(e.ir().interners().legacy_type(r.res)).is_some_and(E::HighBits::anyext) { e.w32().select(flags, cond, a, b) } else { e.select(flags, cond, a, b) };
            e.replace(op, &[v]);
            e.rw().erase(d);
            return true;
        }
        // 条件是只当条件用的比较（[`flag_users`]）：跟前重发比较
        if let Some(d) = e.rw().ssa().value(r.condition).defining_op()
            && flag_users::<E>(e.rw(), d, false)
        {
            let (Some(a), Some(b)) = (e.get(r.true_value), e.get(r.false_value)) else { return false };
            let Some((flags, cond)) = cond_flags(e, d) else { return false };
            let v = if E::width_of(e.ir().interners().legacy_type(r.res)).is_some_and(E::HighBits::anyext) { e.w32().select(flags, cond, a, b) } else { e.select(flags, cond, a, b) };
            e.replace(op, &[v]);
            erase_if_dead(e, d);
            return true;
        }
        let Some(v) = select(e, r) else { return false };
        e.replace(op, &[v]);
        true
    }
}

// ---- 扩展、截断、常量 ----

fn zext<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, r: &llvm::ZExtOp) -> Option<ValueId> {
    let from = value_width(e, r.arg)?;
    let to = E::width_of(e.ir().interners().legacy_type(r.res))?;
    let a = e.get(r.arg)?;
    // i1 本来就是 0 / 1；更宽的零扩展后在目标位宽的正数范围里（目标总比源宽），符号扩展的约定不破；
    // 零扩展的取数已经是零扩展的
    Some(if from == 1 || from >= to || e.zero_extended(a, from) { a } else { e.zext(a, from) })
}

/// `llvm::ZExtOp`（`i128`）
fn wide_zext<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ZExtOp) -> bool {
    wide::extend(e, op, false, r.arg)
}

/// llvm.zext
impl<'a> Select<'a> for llvm::ZExtOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_zext(e, op, self) {
            return true;
        }
        let r = self;
        // 源是只当条件用的比较（[`flag_users`]）：跟前重发比较、按条件码取 0 / 1，不先物化再用
        if let Some(d) = e.rw().ssa().value(r.arg).defining_op()
            && flag_users::<E>(e.rw(), d, false)
        {
            let Some((flags, cond)) = cond_flags(e, d) else { return false };
            let v = e.setcc(flags, cond);
            e.replace(op, &[v]);
            erase_if_dead(e, d);
            return true;
        }
        // 源是上面那种比较的取反：条件码反过来；取反没人用了一起删
        if let Some(c) = not_of(e.rw(), r.arg)
            && let Some(n) = e.rw().ssa().value(r.arg).defining_op()
            && let Some(d) = e.rw().ssa().value(c).defining_op()
            && flag_users::<E>(e.rw(), d, false)
        {
            let Some((flags, cond)) = cond_flags(e, d) else { return false };
            let v = e.setcc(flags, cond ^ 1);
            e.replace(op, &[v]);
            erase_if_dead(e, n);
            erase_if_dead(e, d);
            return true;
        }
        // 只被一次能用 `umull` 的乘法用到：留给乘法直接读源
        let res = e.rw().ssa().op(op).result(0);
        if let [u] = e.rw().ssa().value(res).uses()
            && let user = u.op
            && e.rw().ssa().op(user).is::<llvm::MulOp>()
            && fused_mul(e.rw(), user, true).is_none()
            && mul_u32_parts(e, user).is_some_and(|p| p.iter().any(|s| matches!(*s, U32Src::Llvm(_, Some(z)) if z == op)))
        {
            return false;
        }
        let Some(v) = zext(e, r) else { return false };
        e.replace(op, &[v]);
        true
    }
}

fn sext<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, r: &llvm::SExtOp) -> Option<ValueId> {
    let from = value_width(e, r.arg)?;
    E::width_of(e.ir().interners().legacy_type(r.res))?;
    let a = e.get(r.arg)?;
    Some(match from {
        1 => e.neg(a),
        w if E::HighBits::anyext(w) && !e.sign_extended(a, w) => e.sext(a, w),
        _ => a,
    })
}

/// `llvm::SExtOp`（`i128`）
fn wide_sext<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SExtOp) -> bool {
    wide::extend(e, op, true, r.arg)
}

/// llvm.sext：源已符号扩展，不用指令；`i1` 取负（0 / 1 → 0 / -1）
impl<'a> Select<'a> for llvm::SExtOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_sext(e, op, self) {
            return true;
        }
        let r = self;
        let Some(v) = sext(e, r) else { return false };
        e.replace(op, &[v]);
        true
    }
}

/// 截到 `to` 位：`i1` 取最低位，更窄的整数补符号扩展
fn narrow<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, arg: ValueId, to: u32) -> Option<ValueId> {
    let a = e.get(arg)?;
    Some(match to {
        w if w >= E::XLEN => a,
        1 => e.and_imm(a, 1),
        w if E::HighBits::anyext(w) => a,
        w => e.sext(a, w),
    })
}

fn trunc<'s, 'a, E: ISel<'s, 'a>>(e: &mut E, r: &llvm::TruncOp) -> Option<ValueId> {
    let to = E::width_of(e.ir().interners().legacy_type(r.res))?;
    value_width(e, r.arg)?;
    narrow(e, r.arg, to)
}

/// 从 `i128` 截断：取低半，按约定扩展
/// `llvm::TruncOp`（`i128`）
fn wide_trunc<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::TruncOp) -> bool {
    let Some(w) = E::width_of(e.ir().interners().legacy_type(r.res)) else { return false };
    let Some((lo, _)) = e.pair(r.arg) else { return false };
    let v = match w {
        1 => e.and_imm(lo, 1),
        w if w >= E::XLEN => lo,
        w if E::HighBits::anyext(w) => lo,
        _ => e.sext(lo, w),
    };
    e.replace(op, &[v]);
    true
}

/// llvm.trunc
impl<'a> Select<'a> for llvm::TruncOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_trunc(e, op, self) {
            return true;
        }
        let Some(v) = trunc(e, self) else { return false };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.ptrtoint：同 trunc（指针 64 位）
impl<'a> Select<'a> for llvm::PtrToIntOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let Some(to) = E::width_of(e.ir().interners().legacy_type(r.res)) else { return false };
        let Some(v) = narrow(e, r.arg, to) else { return false };
        e.replace(op, &[v]);
        true
    }
}

/// llvm.inttoptr：零扩展到 64 位（同 LLVM）
impl<'a> Select<'a> for llvm::IntToPtrOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        let rw = &*e.rw();
        let Some(from) = E::width_of(rw.ssa().value(r.arg).ty()) else { return false };
        let Some(a) = e.get(r.arg) else { return false };
        let v = if from == 1 { a } else { e.zext(a, from) };
        e.replace(op, &[v]);
        true
    }
}

/// 常量：拆成两半放进寄存器
/// `llvm::ConstantOp`（`i128`）
fn wide_constant<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, _: &llvm::ConstantOp) -> bool {
    if !wide::wide_result::<E>(e.rw(), op) {
        return false;
    }
    let v = e.rw().ssa().op(op).result(0);
    let Some((lo, hi)) = e.pair(v) else { return false };
    wide::done(e, op, lo, hi)
}

/// llvm.mlir.constant（整数 / 布尔；浮点见各目标的 `float.rs`）
impl<'a> Select<'a> for llvm::ConstantOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        if wide_constant(e, op, self) {
            return true;
        }
        let r = self;
        let rw = &*e.rw();
        if E::width_of(rw.ssa().interners().legacy_type(r.res)).is_none() {
            return fconst(e, op, r);
        }
        let res = rw.ssa().op(op).result(0);
        let Some(v) = e.const_int(res) else { return false };
        let x = e.li(v);
        e.replace(op, &[x]);
        true
    }
}

/// `poison` / `undef` / `zero`：两半都是 0
fn wide_zero<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId) -> bool {
    if !wide::wide_result::<E>(e.rw(), op) {
        return false;
    }
    let z = e.zero();
    wide::done(e, op, z, z)
}

/// llvm.mlir.zero / poison / undef（整数、指针）：0
fn zero<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, ty: Ty) -> bool {
    if wide_zero(e, op) {
        return true;
    }
    let ty = &e.ir().interners().legacy_type(ty).clone();
    if E::width_of(ty).is_none() {
        return fzero(e, op, ty);
    }
    let v = e.li(0);
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for llvm::ZeroOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        zero(e, op, r.res)
    }
}

impl<'a> Select<'a> for llvm::PoisonOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        zero(e, op, r.res)
    }
}

impl<'a> Select<'a> for llvm::UndefOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        zero(e, op, r.res)
    }
}

impl<'a> IntBinary<'a> for llvm::AddOp {
    const EXTEND: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.add(x, y)
    }
    /// `i1` 的加即异或
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        e.xor(a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        if !E::imm_arith(c) {
            return None;
        }
        let r = e.add_imm(a, c);
        Some(ext(e, r, w, extend))
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::add_sub(e, op, a, b, false)
    }
    /// 一边是只被这次加法用的乘法：合成乘加（同 LLVM 的 `madd`；先看右边）
    fn fuse<'s, E: ISel<'s, 'a>>(&self, e: &mut E, op: OpId, w: u32, loose: bool) -> Option<bool>
    where
        'a: 's,
    {
        mul_acc(e, op, (self.lhs, self.rhs), &[self.rhs, self.lhs], w, loose, MulAcc::Add)
    }
}

impl<'a> IntBinary<'a> for llvm::SubOp {
    const EXTEND: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.sub(x, y)
    }
    /// `i1` 的减即异或
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        e.xor(a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        if !(E::imm_arith(c) && E::imm_arith(c.wrapping_neg())) {
            return None;
        }
        let r = e.add_imm(a, -c);
        Some(ext(e, r, w, extend))
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::add_sub(e, op, a, b, true)
    }
    /// 右边是只被这次减法用的乘法：合成乘减（同 LLVM 的 `msub`）。
    /// 试验开关（验证中，默认关，MLIRUNO_EXP_NEGZR）：`0 - y`（全宽）直接 `neg`（`sub` 的 Rn 用零寄存器，y 的移位照样并进去），
    /// 不先 `mov #0`（hashbrown reserve_rehash 每元素两处 `mov x7, #0; sub x8, x7, x15, lsl #4`）
    fn fuse<'s, E: ISel<'s, 'a>>(&self, e: &mut E, op: OpId, w: u32, loose: bool) -> Option<bool>
    where
        'a: 's,
    {
        if E::FEATURES.zero_reg_sub
            && w == E::XLEN
            && e.const_int(self.lhs) == Some(0)
            && e.exp().negzr
            // 右边是乘法时留给下面的乘减合成（`0 - a * b` → `mneg`，乘法跟着这条一起选，单独取它的值会落空）
            && e.rw().ssa().value(self.rhs).defining::<llvm::MulOp>().is_none()
            && let Some(y) = e.get(self.rhs)
        {
            let z = e.zero();
            let r = e.sub(z, y);
            e.replace(op, &[r]);
            return Some(true);
        }
        mul_acc(e, op, (self.lhs, self.rhs), &[self.rhs], w, loose, MulAcc::Sub)
    }
}

impl<'a> IntBinary<'a> for llvm::MulOp {
    const EXTEND: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.mul(x, y)
    }
    /// `i1` 的乘即与
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        e.and(a, b)
    }
    /// 乘常量：目标拆成移位加减（[`ISel::mul_imm`]）
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        let r = e.mul_imm(a, c)?;
        Some(ext(e, r, w, extend))
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::mul(e, op, a, b)
    }
    /// 只被同块一个 `add` / `sub` 用：让给它合成乘加 / 乘减；两边是 `i32` 的零扩展：`umull`（[`ISel::mul_u32`]）
    fn fuse<'s, E: ISel<'s, 'a>>(&self, e: &mut E, op: OpId, _: u32, _: bool) -> Option<bool>
    where
        'a: 's,
    {
        if fused_mul(e.rw(), op, true).is_some() {
            return Some(false);
        }
        let parts = mul_u32_parts(e, op)?;
        let mut regs = [ValueId::default(); 2];
        let mut dead = [None; 2];
        for (i, p) in parts.into_iter().enumerate() {
            regs[i] = match p {
                U32Src::Llvm(v, z) => {
                    dead[i] = z;
                    let Some(r) = e.get(v) else { return Some(false) };
                    r
                }
                U32Src::Reg(r) => r,
            };
        }
        let r = e.mul_u32(regs[0], regs[1]);
        e.replace(op, &[r]);
        for z in dead.into_iter().flatten() {
            e.rw().erase(z);
        }
        Some(true)
    }
}

impl<'a> IntBinary<'a> for llvm::AndOp {
    const EXTEND: bool = false;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    /// 掩码合并链里的 `and`：留给外层 `xor` 一起展开
    fn fuse<'s, E: ISel<'s, 'a>>(&self, e: &mut E, op: OpId, _: u32, _: bool) -> Option<bool>
    where
        'a: 's,
    {
        in_masked_merge(e, op).then_some(false)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.and(x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        e.and(a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, _: u32, _: bool) -> Option<ValueId> {
        E::imm_logic(c).then(|| e.and_imm(a, c as u64))
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::bitwise(e, op, a, b, |e, x, y| e.and(x, y))
    }
}

impl<'a> IntBinary<'a> for llvm::OrOp {
    const EXTEND: bool = false;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.or(x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        e.or(a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, _: u32, _: bool) -> Option<ValueId> {
        E::imm_logic(c).then(|| e.or_imm(a, c))
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::bitwise(e, op, a, b, |e, x, y| e.or(x, y))
    }
}

/// 掩码合并 `((x ^ y) & m) ^ y`（各操作数次序都认）：外层 `xor` 是 `outer`，（中间的 `and`，内层的 `xor`，x，y，m）。
/// 内层 `xor` 与 `and` 都只给这条链用、m 不是常量、宽度不超过寄存器宽时才算（同 LLVM DAGCombiner::unfoldMaskedMerge 的认法）
fn masked_merge(ssa: &mlirformat::SsaCfg<'_>, outer: OpId) -> Option<(OpId, OpId, ValueId, ValueId, ValueId)> {
    let o = ssa.op(outer).get::<llvm::XOrOp>()?;
    let single = |v: ValueId| ssa.value(v).uses().len() == 1;
    for (a, y) in [(o.lhs, o.rhs), (o.rhs, o.lhs)] {
        let Some(and_op) = ssa.value(a).defining_op().filter(|&d| ssa.op(d).is::<llvm::AndOp>()) else { continue };
        let and = ssa.op(and_op).get::<llvm::AndOp>()?;
        if !single(a) {
            continue;
        }
        for (b, m) in [(and.lhs, and.rhs), (and.rhs, and.lhs)] {
            let Some(xor_op) = ssa.value(b).defining_op().filter(|&d| ssa.op(d).is::<llvm::XOrOp>()) else { continue };
            let xo = ssa.op(xor_op).get::<llvm::XOrOp>()?;
            let x = if xo.lhs == y {
                xo.rhs
            } else if xo.rhs == y {
                xo.lhs
            } else {
                continue;
            };
            if !single(b) || ssa.value(m).defining::<llvm::ConstantOp>().is_some() || ssa.value(x).defining::<llvm::ConstantOp>().is_some() {
                continue;
            }
            return Some((and_op, xor_op, x, y, m));
        }
    }
    None
}

/// `op`（`and` 或内层 `xor`）是某个掩码合并链的一环、整条链由外层 `xor` 一起展开：先不转换它
fn in_masked_merge<'s, 'a: 's, E: ISel<'s, 'a>>(e: &E, op: OpId) -> bool {
    if !E::FEATURES.and_not {
        return false;
    }
    let ssa = e.ir();
    let up = |o: OpId| -> Option<OpId> {
        let r = *ssa.op(o).results().first()?;
        match ssa.value(r).uses() {
            [u] => Some(u.op),
            _ => None,
        }
    };
    // 自己是 `and`：唯一用处是外层；自己是内层 `xor`：唯一用处是 `and`，它的唯一用处是外层
    let outer = if ssa.op(op).is::<llvm::AndOp>() { up(op) } else { up(op).and_then(up) };
    // 与外层展开同样的宽度条件，否则外层不展开、这里又跳过，链上的 op 没人转换
    // 使用者可能是没有结果的 op（store 等）：先认外层是 `xor`，再取结果
    let fits = |x: OpId| ssa.op(x).is::<llvm::XOrOp>() && ssa.op(x).results().first().is_some_and(|&r| value_width(e, r).is_some_and(|w| w > 1 && w <= E::XLEN));
    outer.filter(|&x| fits(x)).and_then(|x| masked_merge(ssa, x)).is_some_and(|(a, b, ..)| a == op || b == op)
}

/// 掩码合并展开成 `(x & m) | (y & ~m)`（同 LLVM DAGCombiner::unfoldMaskedMerge：目标有与非时，`and` 与 `bic` 并行、再 `orr`，
/// 掩码 m 上比 `eor; and; eor` 少一级依赖）。sha1 前 20 轮的 Ch = (b & c) | (~b & d) 被中端规范成 `((c ^ d) & b) ^ d`，b 是
/// 上一轮刚算出的值、在关键路径上（A510 顺序核每轮多一拍）
fn unfold_masked_merge<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId) -> Option<bool> {
    if !E::FEATURES.and_not {
        return None;
    }
    let (and_op, xor_op, x, y, m) = masked_merge(e.ir(), op)?;
    let r = e.ir().op(op).result(0);
    if !value_width(e, r).is_some_and(|w| w > 1 && w <= E::XLEN) {
        return None;
    }
    let (Some(xr), Some(yr), Some(mr)) = (e.get(x), e.get(y), e.get(m)) else { return Some(false) };
    let t = e.and(xr, mr);
    let n = e.and_not(yr, mr);
    let v = e.or(t, n);
    e.replace(op, &[v]);
    e.rw().erase(and_op);
    e.rw().erase(xor_op);
    Some(true)
}

impl<'a> IntBinary<'a> for llvm::XOrOp {
    const EXTEND: bool = false;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    /// 外层：掩码合并展开（[`unfold_masked_merge`]）；内层：留给外层
    fn fuse<'s, E: ISel<'s, 'a>>(&self, e: &mut E, op: OpId, _: u32, _: bool) -> Option<bool>
    where
        'a: 's,
    {
        if in_masked_merge(e, op) {
            return Some(false);
        }
        unfold_masked_merge(e, op)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.xor(x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        e.xor(a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, _: u32, _: bool) -> Option<ValueId> {
        E::imm_logic(c).then(|| e.xor_imm(a, c))
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::bitwise(e, op, a, b, |e, x, y| e.xor(x, y))
    }
}

impl<'a> IntBinary<'a> for llvm::ShlOp {
    const EXTEND: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.shl_var(x, y)
    }
    /// 移位量只能是 0
    fn bool_op<'s, E: ISel<'s, 'a>>(_: &mut E, a: ValueId, _: ValueId) -> ValueId {
        a
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        let s = shamt(c, w)?;
        let r = e.shl(a, s);
        Some(ext(e, r, w, extend))
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::shift(e, op, wide::Shift::Shl, a, b)
    }
}

impl<'a> IntBinary<'a> for llvm::LShrOp {
    const EXTEND: bool = true;
    const ZEXT_LHS: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.lshr_var(x, y)
    }
    /// 移位量只能是 0
    fn bool_op<'s, E: ISel<'s, 'a>>(_: &mut E, a: ValueId, _: ValueId) -> ValueId {
        a
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, _: bool) -> Option<ValueId> {
        // 零扩展后右移至少一位：结果在 w 位的正数范围里，不用补符号扩展
        match shamt(c, w)? {
            0 => Some(a),
            s => {
                // 高位不定义的约定下左边已零扩展（见 int_op），32 位形式直接右移
                let z = if w < E::XLEN && !E::HighBits::anyext(w) && !E::HighBits::w32_sext(w) { e.zext(a, w) } else { a };
                Some(e.lshr(z, s))
            }
        }
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::shift(e, op, wide::Shift::LShr, a, b)
    }
}

impl<'a> IntBinary<'a> for llvm::AShrOp {
    const EXTEND: bool = false;
    const SEXT_LHS: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.ashr_var(x, y)
    }
    /// 移位量只能是 0
    fn bool_op<'s, E: ISel<'s, 'a>>(_: &mut E, a: ValueId, _: ValueId) -> ValueId {
        a
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, _: bool) -> Option<ValueId> {
        match shamt(c, w)? {
            0 => Some(a),
            s => Some(e.ashr(a, s)),
        }
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::shift(e, op, wide::Shift::AShr, a, b)
    }
}

impl<'a> IntBinary<'a> for llvm::SDivOp {
    const EXTEND: bool = false;
    const SEXT_LHS: bool = true;
    const SEXT_RHS: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.divrem(true, false, x, y)
    }
    /// 除数只能是 1
    fn bool_op<'s, E: ISel<'s, 'a>>(_: &mut E, a: ValueId, _: ValueId) -> ValueId {
        a
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::divide(e, op, "div", a, b)
    }
}

impl<'a> IntBinary<'a> for llvm::UDivOp {
    const EXTEND: bool = true;
    const ZEXT_LHS: bool = true;
    const ZEXT_RHS: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.divrem(false, false, x, y)
    }
    /// 除数只能是 1
    fn bool_op<'s, E: ISel<'s, 'a>>(_: &mut E, a: ValueId, _: ValueId) -> ValueId {
        a
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::divide(e, op, "udiv", a, b)
    }
}

impl<'a> IntBinary<'a> for llvm::SRemOp {
    const EXTEND: bool = false;
    const SEXT_LHS: bool = true;
    const SEXT_RHS: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.divrem(true, true, x, y)
    }
    /// 除数只能是 1，余数为 0
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, _: ValueId, _: ValueId) -> ValueId {
        e.li(0)
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::divide(e, op, "mod", a, b)
    }
}

impl<'a> IntBinary<'a> for llvm::URemOp {
    const EXTEND: bool = true;
    const ZEXT_LHS: bool = true;
    const ZEXT_RHS: bool = true;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        e.divrem(false, true, x, y)
    }
    /// 除数只能是 1，余数为 0
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, _: ValueId, _: ValueId) -> ValueId {
        e.li(0)
    }
    fn wide<'s, E: ISel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId) -> bool
    where
        'a: 's,
    {
        wide::divide(e, op, "umod", a, b)
    }
}

/// 登记目标 `T` 的 llvm 整数选指令（静态的类型列表）
// ---- arith / index 的整数二元运算：选法与 llvm 的同名运算完全一样，委托给它的 impl ----
// 不带乘加合成（`fuse` 用缺省；旧 arith 路径没有），i128 不接（`wide` 返回 false，留给目标自己的规则）

impl<'a> IntBinary<'a> for arith::AddI {
    const EXTEND: bool = <llvm::AddOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::AddOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::AddOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::AddOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::AddOp {
    const EXTEND: bool = <llvm::AddOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::AddOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::AddOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::AddOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::SubI {
    const EXTEND: bool = <llvm::SubOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::SubOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::SubOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::SubOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::SubOp {
    const EXTEND: bool = <llvm::SubOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::SubOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::SubOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::SubOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::MulI {
    const EXTEND: bool = <llvm::MulOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::MulOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::MulOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::MulOp {
    const EXTEND: bool = <llvm::MulOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::MulOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::MulOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::AndI {
    const EXTEND: bool = <llvm::AndOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::AndOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::AndOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::AndOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::AndOp {
    const EXTEND: bool = <llvm::AndOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::AndOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::AndOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::AndOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::OrI {
    const EXTEND: bool = <llvm::OrOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::OrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::OrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::OrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::OrOp {
    const EXTEND: bool = <llvm::OrOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::OrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::OrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::OrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::XOrI {
    const EXTEND: bool = <llvm::XOrOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::XOrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::XOrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::XOrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::XOrOp {
    const EXTEND: bool = <llvm::XOrOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::XOrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::XOrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::XOrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::ShLI {
    const EXTEND: bool = <llvm::ShlOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::ShlOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::ShlOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::ShlOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::ShlOp {
    const EXTEND: bool = <llvm::ShlOp as IntBinary<'a>>::EXTEND;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::ShlOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::ShlOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::ShlOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::ShRUI {
    const EXTEND: bool = <llvm::LShrOp as IntBinary<'a>>::EXTEND;
    const ZEXT_LHS: bool = <llvm::LShrOp as IntBinary<'a>>::ZEXT_LHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::LShrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::LShrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::LShrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::ShrUOp {
    const EXTEND: bool = <llvm::LShrOp as IntBinary<'a>>::EXTEND;
    const ZEXT_LHS: bool = <llvm::LShrOp as IntBinary<'a>>::ZEXT_LHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::LShrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::LShrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::LShrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::ShRSI {
    const EXTEND: bool = <llvm::AShrOp as IntBinary<'a>>::EXTEND;
    const SEXT_LHS: bool = <llvm::AShrOp as IntBinary<'a>>::SEXT_LHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::AShrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::AShrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::AShrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::ShrSOp {
    const EXTEND: bool = <llvm::AShrOp as IntBinary<'a>>::EXTEND;
    const SEXT_LHS: bool = <llvm::AShrOp as IntBinary<'a>>::SEXT_LHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::AShrOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::AShrOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn imm<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, c: i64, w: u32, extend: bool) -> Option<ValueId> {
        <llvm::AShrOp as IntBinary<'a>>::imm(e, a, c, w, extend)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::DivSI {
    const EXTEND: bool = <llvm::SDivOp as IntBinary<'a>>::EXTEND;
    const SEXT_LHS: bool = <llvm::SDivOp as IntBinary<'a>>::SEXT_LHS;
    const SEXT_RHS: bool = <llvm::SDivOp as IntBinary<'a>>::SEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::SDivOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::SDivOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::DivSOp {
    const EXTEND: bool = <llvm::SDivOp as IntBinary<'a>>::EXTEND;
    const SEXT_LHS: bool = <llvm::SDivOp as IntBinary<'a>>::SEXT_LHS;
    const SEXT_RHS: bool = <llvm::SDivOp as IntBinary<'a>>::SEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::SDivOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::SDivOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::DivUI {
    const EXTEND: bool = <llvm::UDivOp as IntBinary<'a>>::EXTEND;
    const ZEXT_LHS: bool = <llvm::UDivOp as IntBinary<'a>>::ZEXT_LHS;
    const ZEXT_RHS: bool = <llvm::UDivOp as IntBinary<'a>>::ZEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::UDivOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::UDivOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::DivUOp {
    const EXTEND: bool = <llvm::UDivOp as IntBinary<'a>>::EXTEND;
    const ZEXT_LHS: bool = <llvm::UDivOp as IntBinary<'a>>::ZEXT_LHS;
    const ZEXT_RHS: bool = <llvm::UDivOp as IntBinary<'a>>::ZEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::UDivOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::UDivOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::RemSI {
    const EXTEND: bool = <llvm::SRemOp as IntBinary<'a>>::EXTEND;
    const SEXT_LHS: bool = <llvm::SRemOp as IntBinary<'a>>::SEXT_LHS;
    const SEXT_RHS: bool = <llvm::SRemOp as IntBinary<'a>>::SEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::SRemOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::SRemOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::RemSOp {
    const EXTEND: bool = <llvm::SRemOp as IntBinary<'a>>::EXTEND;
    const SEXT_LHS: bool = <llvm::SRemOp as IntBinary<'a>>::SEXT_LHS;
    const SEXT_RHS: bool = <llvm::SRemOp as IntBinary<'a>>::SEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::SRemOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::SRemOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for arith::RemUI {
    const EXTEND: bool = <llvm::URemOp as IntBinary<'a>>::EXTEND;
    const ZEXT_LHS: bool = <llvm::URemOp as IntBinary<'a>>::ZEXT_LHS;
    const ZEXT_RHS: bool = <llvm::URemOp as IntBinary<'a>>::ZEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::URemOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::URemOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

impl<'a> IntBinary<'a> for index::RemUOp {
    const EXTEND: bool = <llvm::URemOp as IntBinary<'a>>::EXTEND;
    const ZEXT_LHS: bool = <llvm::URemOp as IntBinary<'a>>::ZEXT_LHS;
    const ZEXT_RHS: bool = <llvm::URemOp as IntBinary<'a>>::ZEXT_RHS;
    fn operands(&self) -> (ValueId, ValueId) {
        (self.lhs, self.rhs)
    }
    fn reg<'s, E: ISel<'s, 'a>>(e: &mut E, x: ValueId, y: ValueId) -> ValueId {
        <llvm::URemOp as IntBinary<'a>>::reg(e, x, y)
    }
    fn bool_op<'s, E: ISel<'s, 'a>>(e: &mut E, a: ValueId, b: ValueId) -> ValueId {
        <llvm::URemOp as IntBinary<'a>>::bool_op(e, a, b)
    }
    fn wide<'s, E: ISel<'s, 'a>>(_: &mut E, _: OpId, _: ValueId, _: ValueId) -> bool
    where
        'a: 's,
    {
        false
    }
}

/// 登记 arith / index 的整数二元运算（与 llvm 的同一套 [`IntBinary`] 选法；i128 不接，留给目标自己的规则）

/// arith.cmpi / index.cmp / arith.select：与 llvm.icmp / llvm.select 同一段选法（比较合进跳转、选择经 behavior 认）
impl<'a> Select<'a> for arith::CmpI {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let c = self.int_cmp();
        llvm::ICmpOp { lhs: c.lhs, rhs: c.rhs, predicate: c.predicate, res: self.result, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for index::CmpOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let c = self.int_cmp();
        llvm::ICmpOp { lhs: c.lhs, rhs: c.rhs, predicate: c.predicate, res: self.result, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for arith::Select {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::SelectOp { condition: self.condition, true_value: self.true_value, false_value: self.false_value, res: self.result, ..Default::default() }.select(op, e)
    }
}

/// arith / index 的整数位宽转换（含 `index`）：变宽扩展（`signed` 为符号扩展），变窄截断（同 llvm.sext / zext / trunc 的选法），
/// 等宽不用指令
fn resize<'s, 'a: 's, E: ISel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId, out: Ty) -> bool {
    let (Some(from), Some(to)) = (value_width(e, arg), E::width_of(e.ir().interners().legacy_type(out))) else { return false };
    if from > to {
        return llvm::TruncOp { arg, res: out, ..Default::default() }.select(op, e);
    }
    if from < to {
        return if signed { llvm::SExtOp { arg, res: out, ..Default::default() }.select(op, e) } else { llvm::ZExtOp { arg, res: out, ..Default::default() }.select(op, e) };
    }
    let Some(v) = e.get(arg) else { return false };
    e.replace(op, &[v]);
    true
}

impl<'a> Select<'a> for arith::ExtSI {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        resize(e, op, true, self.input, self.out)
    }
}

impl<'a> Select<'a> for arith::ExtUI {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        resize(e, op, false, self.input, self.out)
    }
}

impl<'a> Select<'a> for arith::TruncI {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        resize(e, op, true, self.input, self.out)
    }
}

impl<'a> Select<'a> for arith::IndexCast {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        resize(e, op, true, self.input, self.out)
    }
}

impl<'a> Select<'a> for arith::IndexCastUI {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        resize(e, op, false, self.input, self.out)
    }
}

impl<'a> Select<'a> for index::CastSOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        resize(e, op, true, self.input, self.output)
    }
}

impl<'a> Select<'a> for index::CastUOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        resize(e, op, false, self.input, self.output)
    }
}

impl<'a> Select<'a> for arith::Constant {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::ConstantOp { value: self.value.clone(), res: self.result, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for index::ConstantOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::ConstantOp { value: self.value.clone(), res: self.result, ..Default::default() }.select(op, e)
    }
}

impl<'a> Select<'a> for index::BoolConstantOp {
    fn select<'s, E: ISel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        llvm::ConstantOp { value: self.value.clone(), res: self.result, ..Default::default() }.select(op, e)
    }
}

pub(crate) fn register_arith<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, arith::ExtSI>::new(target)).add(SelectRule::<T, arith::ExtUI>::new(target)).add(SelectRule::<T, arith::TruncI>::new(target));
    t.add(SelectRule::<T, arith::IndexCast>::new(target)).add(SelectRule::<T, arith::IndexCastUI>::new(target));
    t.add(SelectRule::<T, index::CastSOp>::new(target)).add(SelectRule::<T, index::CastUOp>::new(target));
    t.add(SelectRule::<T, arith::Constant>::new(target)).add(SelectRule::<T, index::ConstantOp>::new(target)).add(SelectRule::<T, index::BoolConstantOp>::new(target));
    t.add(SelectRule::<T, arith::CmpI>::new(target)).add(SelectRule::<T, index::CmpOp>::new(target)).add(SelectRule::<T, arith::Select>::new(target));
    t.add(SelectRule::<T, arith::AddI>::new(target)).add(SelectRule::<T, arith::SubI>::new(target)).add(SelectRule::<T, arith::MulI>::new(target));
    t.add(SelectRule::<T, arith::AndI>::new(target)).add(SelectRule::<T, arith::OrI>::new(target)).add(SelectRule::<T, arith::XOrI>::new(target));
    t.add(SelectRule::<T, arith::ShLI>::new(target)).add(SelectRule::<T, arith::ShRUI>::new(target)).add(SelectRule::<T, arith::ShRSI>::new(target));
    t.add(SelectRule::<T, arith::DivSI>::new(target)).add(SelectRule::<T, arith::DivUI>::new(target));
    t.add(SelectRule::<T, arith::RemSI>::new(target)).add(SelectRule::<T, arith::RemUI>::new(target));
    t.add(SelectRule::<T, index::AddOp>::new(target)).add(SelectRule::<T, index::SubOp>::new(target)).add(SelectRule::<T, index::MulOp>::new(target));
    t.add(SelectRule::<T, index::AndOp>::new(target)).add(SelectRule::<T, index::OrOp>::new(target)).add(SelectRule::<T, index::XOrOp>::new(target));
    t.add(SelectRule::<T, index::ShlOp>::new(target)).add(SelectRule::<T, index::ShrUOp>::new(target)).add(SelectRule::<T, index::ShrSOp>::new(target));
    t.add(SelectRule::<T, index::DivSOp>::new(target)).add(SelectRule::<T, index::DivUOp>::new(target));
    t.add(SelectRule::<T, index::RemSOp>::new(target)).add(SelectRule::<T, index::RemUOp>::new(target));
}

pub(crate) fn register<T: ISelTarget>(t: &mut RuleTable, target: T) {
    t.add(SelectRule::<T, llvm::AddOp>::new(target)).add(SelectRule::<T, llvm::SubOp>::new(target)).add(SelectRule::<T, llvm::MulOp>::new(target));
    t.add(SelectRule::<T, llvm::AndOp>::new(target)).add(SelectRule::<T, llvm::OrOp>::new(target)).add(SelectRule::<T, llvm::XOrOp>::new(target));
    t.add(SelectRule::<T, llvm::ShlOp>::new(target)).add(SelectRule::<T, llvm::LShrOp>::new(target)).add(SelectRule::<T, llvm::AShrOp>::new(target));
    t.add(SelectRule::<T, llvm::SDivOp>::new(target)).add(SelectRule::<T, llvm::UDivOp>::new(target));
    t.add(SelectRule::<T, llvm::SRemOp>::new(target)).add(SelectRule::<T, llvm::URemOp>::new(target));
    t.add(SelectRule::<T, llvm::ICmpOp>::new(target)).add(SelectRule::<T, llvm::SelectOp>::new(target)).add(SelectRule::<T, llvm::ZExtOp>::new(target));
    t.add(SelectRule::<T, llvm::SExtOp>::new(target)).add(SelectRule::<T, llvm::TruncOp>::new(target)).add(SelectRule::<T, llvm::PtrToIntOp>::new(target));
    t.add(SelectRule::<T, llvm::IntToPtrOp>::new(target)).add(SelectRule::<T, llvm::ConstantOp>::new(target));
    t.add(SelectRule::<T, llvm::ZeroOp>::new(target)).add(SelectRule::<T, llvm::PoisonOp>::new(target)).add(SelectRule::<T, llvm::UndefOp>::new(target));
}
