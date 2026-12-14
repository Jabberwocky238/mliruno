//! `i128` 的选指令：值放在一对 64 位寄存器里（低半、高半），同 LLVM 类型合法化的 `ExpandInteger`。
//!
//! - 加减：低半运算后比较求进位 / 借位（比较 + 置位），加进 / 减出高半；与、或、异或按半做；
//!   乘：低半之积的高 64 位（`mulhu`）加上两个交叉积。
//! - 移位：常量移位量直接拼；变量移位量（只看低半的低 7 位）先按"< 64"拼，再按第 6 位条件选择"≥ 64"的结果。
//! - 比较：相等看两半异或的或；大小看高半，高半相等时看低半（无符号），条件选择。
//! - 扩展、截断、常量、`select`、取数存数按半做；`ctlz` / `cttz` 两半各算再选；`bswap` / `bitreverse` 两半各翻再交换
//!   （目标有翻转指令时）；除法、取余、与浮点互转调 compiler-rt / libgcc（`__divti3` / `__floattidf` …）。
//! - 各 op 的 [`Select`] 先试这里的同名函数：不是 `i128` 时返回 `false`、不改 IR，接着走窄整数 / 浮点的展开。

use alloc::string::String;

use mlircontext::{FloatKind, OpId, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::int::Bin;
use super::{Isel, IselTarget, Ret, Select, SelectRule, is_wide};
use crate::{Rewriter, RuleTable};

/// 结果是不是 `i128`
fn wide_result(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    is_wide(rw.ssa().value(rw.ssa().op(op).result(0)).ty())
}

/// 用一对值替换 `op` 的结果
fn done<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, lo: ValueId, hi: ValueId) -> bool {
    e.replace_many(op, &[lo, hi]);
    true
}

/// 发射器 `E` 的条件码（相等，不等，无符号小于）
fn cc<'s, 'a, E: Isel<'s, 'a>>(_: &E) -> (u8, u8, u8) {
    (E::EQ, E::NE, E::LO)
}

/// 两个 `i128` 操作数的（低半，高半）
#[allow(clippy::type_complexity)]
fn operands<'s, 'a>(e: &mut impl Isel<'s, 'a>, a: ValueId, b: ValueId) -> Option<((ValueId, ValueId), (ValueId, ValueId))> {
    Some((e.pair(a)?, e.pair(b)?))
}

/// 加（`sub` 为减）
fn add_sub<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, a: ValueId, b: ValueId, sub: bool) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some(((a0, a1), (b0, b1))) = operands(e, a, b) else { return false };
    let lo_cc = cc(e).2;
    let (lo, hi) = if sub {
        // 借位：a0 < b0（无符号）
        let lo = e.sub(a0, b0);
        let f = e.cmp(a0, b0);
        let borrow = e.setcc(f, lo_cc);
        let hi = e.sub(a1, b1);
        (lo, e.sub(hi, borrow))
    } else {
        // 进位：和 < 加数（无符号）
        let lo = e.add(a0, b0);
        let f = e.cmp(lo, a0);
        let carry = e.setcc(f, lo_cc);
        let hi = e.add(a1, b1);
        (lo, e.add(hi, carry))
    };
    done(e, op, lo, hi)
}

/// 二元运算（`i128`）
pub(super) fn binary<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, k: Bin, a: ValueId, b: ValueId) -> bool {
    match k {
        Bin::Add => add_sub(e, op, a, b, false),
        Bin::Sub => add_sub(e, op, a, b, true),
        Bin::Mul => mul(e, op, a, b),
        Bin::And => bitwise(e, op, Bit::And, a, b),
        Bin::Or => bitwise(e, op, Bit::Or, a, b),
        Bin::Xor => bitwise(e, op, Bit::Xor, a, b),
        Bin::Shl => shift(e, op, Shift::Shl, a, b),
        Bin::LShr => shift(e, op, Shift::LShr, a, b),
        Bin::AShr => shift(e, op, Shift::AShr, a, b),
        Bin::SDiv => divide(e, op, "div", a, b),
        Bin::UDiv => divide(e, op, "udiv", a, b),
        Bin::SRem => divide(e, op, "mod", a, b),
        Bin::URem => divide(e, op, "umod", a, b),
    }
}




/// `i128` 值 `v` 的高 64 位已知为 0：自不宽于 64 位的整数 `zext` 来，或高半为 0 的常量
fn hi_zero(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    let ssa = rw.ssa();
    if let Some(z) = ssa.value(v).defining::<llvm::ZExtOp>() {
        return ssa.value(z.arg).ty().int_width().is_some_and(|(w, _)| w <= 64);
    }
    ssa.value(v).defining::<llvm::ConstantOp>().is_some_and(|c| match &c.value {
        mlircontext::Attribute::Int { lit, .. } => lit.trim().parse::<u64>().is_ok(),
        _ => false,
    })
}

/// 乘：低半之积的高 64 位加上两个交叉积
fn mul<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, lhs: ValueId, rhs: ValueId) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    // 高半已知为 0 的（`zext` 自不宽于 64 位、高半为 0 的常量）不用算交叉积：u64 × u64 → u128 只要 `mul` + `umulh`
    let (za, zb) = (hi_zero(e.rw(), lhs), hi_zero(e.rw(), rhs));
    let Some(((a0, a1), (b0, b1))) = operands(e, lhs, rhs) else { return false };
    // 规则按 op 次序跑，`zext` 多半已先换成一对值（高半是零寄存器），上面按 llvm op 认不出：再按换出来的高半认
    let z = e.zero();
    let (za, zb) = (za || a1 == z, zb || b1 == z);
    let lo = e.mul(a0, b0);
    let mut hi = e.mulhu(a0, b0);
    if !zb {
        hi = e.mul_add(a0, b1, hi);
    }
    if !za {
        hi = e.mul_add(a1, b0, hi);
    }
    done(e, op, lo, hi)
}

/// 按位运算
#[derive(Clone, Copy)]
enum Bit {
    And,
    Or,
    Xor,
}

fn bitwise<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, k: Bit, a: ValueId, b: ValueId) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some(((a0, a1), (b0, b1))) = operands(e, a, b) else { return false };
    let mut f = |x, y| match k {
        Bit::And => e.and(x, y),
        Bit::Or => e.or(x, y),
        Bit::Xor => e.xor(x, y),
    };
    let lo = f(a0, b0);
    let hi = f(a1, b1);
    done(e, op, lo, hi)
}




/// 移位的种类
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shift {
    Shl,
    LShr,
    AShr,
}

fn shift<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, k: Shift, a: ValueId, amount: ValueId) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some((a0, a1)) = e.pair(a) else { return false };
    let (lo, hi) = match e.const_wide(amount) {
        Some(n) => shift_const(e, k, a0, a1, (n & 127) as u32),
        None => {
            let Some((s, _)) = e.pair(amount) else { return false };
            shift_var(e, k, a0, a1, s)
        }
    };
    done(e, op, lo, hi)
}

/// 常量移位量 `n`（0..128）
fn shift_const<'s, 'a>(e: &mut impl Isel<'s, 'a>, k: Shift, a0: ValueId, a1: ValueId, n: u32) -> (ValueId, ValueId) {
    if n == 0 {
        return (a0, a1);
    }
    let m = n as u8;
    match k {
        Shift::Shl if n < 64 => {
            let lo = e.shl(a0, m);
            let x = e.shl(a1, m);
            let y = e.lshr(a0, 64 - m);
            (lo, e.or(x, y))
        }
        Shift::Shl => {
            let z = e.zero();
            let hi = if n == 64 { a0 } else { e.shl(a0, m - 64) };
            (z, hi)
        }
        Shift::LShr | Shift::AShr if n < 64 => {
            let x = e.lshr(a0, m);
            let y = e.shl(a1, 64 - m);
            let lo = e.or(x, y);
            let hi = if k == Shift::AShr { e.ashr(a1, m) } else { e.lshr(a1, m) };
            (lo, hi)
        }
        Shift::LShr => {
            let lo = if n == 64 { a1 } else { e.lshr(a1, m - 64) };
            (lo, e.zero())
        }
        Shift::AShr => {
            let lo = if n == 64 { a1 } else { e.ashr(a1, m - 64) };
            (lo, e.ashr(a1, 63))
        }
    }
}

/// 变量移位量 `s`（看低 7 位；目标的变量移位只看低 6 位）
fn shift_var<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, k: Shift, a0: ValueId, a1: ValueId, s: ValueId) -> (ValueId, ValueId) {
    // 63 - (s mod 64) 即 ~s 的低 6 位：x >> 1 >> (63 - s) 是 x >> (64 - s)，s = 0 时为 0
    let ns = e.not(s);
    let big = e.and_imm(s, 64);
    let z = e.zero();
    match k {
        Shift::Shl => {
            let lo = e.shl_var(a0, s);
            let x = e.shl_var(a1, s);
            let t = e.lshr(a0, 1);
            let y = e.lshr_var(t, ns);
            let hi = e.or(x, y);
            // s ≥ 64：高半是 a0 << (s - 64)（即 `lo`），低半是 0；比较紧挨着条件选择
            let f = e.test(big);
            let hi = e.select(f, E::NE, lo, hi);
            let lo = e.select(f, E::NE, z, lo);
            (lo, hi)
        }
        Shift::LShr | Shift::AShr => {
            let x = e.lshr_var(a0, s);
            let t = e.shl(a1, 1);
            let y = e.shl_var(t, ns);
            let lo = e.or(x, y);
            let hi = if k == Shift::AShr { e.ashr_var(a1, s) } else { e.lshr_var(a1, s) };
            // s ≥ 64：低半是 a1 >> (s - 64)（即 `hi`），高半是 0 或符号
            let fill = if k == Shift::AShr { e.ashr(a1, 63) } else { z };
            let f = e.test(big);
            let lo = e.select(f, E::NE, hi, lo);
            let hi = e.select(f, E::NE, fill, hi);
            (lo, hi)
        }
    }
}




/// 调库函数 `name`，结果是 `rets` 类的值；结果是 `i128` 时为一对
fn libcall<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, name: String, args: &[ValueId], rets: &[Ret]) -> bool {
    let Some(vals) = e.libcall(name, args, rets) else { return false };
    if vals.len() == 2 {
        e.replace_many(op, &vals);
    } else {
        e.replace(op, &vals);
    }
    true
}

/// 除法 / 取余：`__{u,}{div,mod}ti3`
fn divide<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, base: &str, a: ValueId, b: ValueId) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    libcall(e, op, alloc::format!("__{base}ti3"), &[a, b], &[Ret::X64, Ret::X64])
}





/// `i128` 比较的结果（0 / 1）
fn compare<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, p: ICmpPredicate, a: ValueId, b: ValueId) -> Option<ValueId> {
    let ((a0, a1), (b0, b1)) = operands(e, a, b)?;
    let v = match p {
        ICmpPredicate::Eq | ICmpPredicate::Ne => {
            let x = e.xor(a0, b0);
            let y = e.xor(a1, b1);
            let d = e.or(x, y);
            let f = e.test(d);
            e.setcc(f, E::int_cond(p, 64))
        }
        _ => {
            // 低半总按无符号比
            let unsigned = match p {
                ICmpPredicate::Slt => ICmpPredicate::Ult,
                ICmpPredicate::Sle => ICmpPredicate::Ule,
                ICmpPredicate::Sgt => ICmpPredicate::Ugt,
                ICmpPredicate::Sge => ICmpPredicate::Uge,
                q => q,
            };
            let fl = e.cmp(a0, b0);
            let lo = e.setcc(fl, E::int_cond(unsigned, 64));
            let fh = e.cmp(a1, b1);
            let hi = e.setcc(fh, E::int_cond(p, 64));
            e.select(fh, E::EQ, lo, hi)
        }
    };
    Some(v)
}

/// `llvm::ICmpOp`（`i128`）
pub(super) fn icmp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ICmpOp) -> bool {
    if !is_wide(e.rw().ssa().value(r.lhs).ty()) {
        return false;
    }
    let Some(v) = compare(e, r.predicate, r.lhs, r.rhs) else { return false };
    e.replace(op, &[v]);
    true
}

fn halves<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, r: &llvm::SelectOp) -> Option<(ValueId, ValueId)> {
    let c = e.get(r.condition)?;
    let ((t0, t1), (f0, f1)) = operands(e, r.true_value, r.false_value)?;
    let f = e.test(c);
    let lo = e.select(f, E::NE, t0, f0);
    let hi = e.select(f, E::NE, t1, f1);
    Some((lo, hi))
}

/// `llvm::SelectOp`（`i128`）
pub(super) fn select<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SelectOp) -> bool {
    if !is_wide(&r.res) {
        return false;
    }
    let Some((lo, hi)) = halves(e, r) else { return false };
    done(e, op, lo, hi)
}

/// 扩展到 `i128`（值已按约定符号扩展到 64 位）
fn extend<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some(w) = E::width_of(e.rw().ssa().value(arg).ty()) else { return false };
    let Some(x) = e.get(arg) else { return false };
    let (lo, hi) = if signed {
        let lo = if w == 1 { e.neg(x) } else { x };
        let hi = e.ashr(lo, 63);
        (lo, hi)
    } else {
        (e.zext(x, w), e.zero())
    };
    done(e, op, lo, hi)
}

/// `llvm::ZExtOp`（`i128`）
pub(super) fn zext<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ZExtOp) -> bool {
    extend(e, op, false, r.arg)
}

/// `llvm::SExtOp`（`i128`）
pub(super) fn sext<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SExtOp) -> bool {
    extend(e, op, true, r.arg)
}

/// 从 `i128` 截断：取低半，按约定扩展
/// `llvm::TruncOp`（`i128`）
pub(super) fn trunc<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::TruncOp) -> bool {
    let Some(w) = E::width_of(&r.res) else { return false };
    let Some((lo, _)) = e.pair(r.arg) else { return false };
    let v = match w {
        1 => e.and_imm(lo, 1),
        64 => lo,
        _ => e.sext(lo, w),
    };
    e.replace(op, &[v]);
    true
}

/// 常量：拆成两半放进寄存器
/// `llvm::ConstantOp`（`i128`）
pub(super) fn constant<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, _: &llvm::ConstantOp) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let v = e.rw().ssa().op(op).result(0);
    let Some((lo, hi)) = e.pair(v) else { return false };
    done(e, op, lo, hi)
}

/// `poison` / `undef` / `zero`：两半都是 0
pub(super) fn zero<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let z = e.zero();
    done(e, op, z, z)
}

/// 非原子的
fn plain(o: Option<llvm::AtomicOrdering>) -> bool {
    matches!(o, None | Some(llvm::AtomicOrdering::NotAtomic))
}

/// 取数：两次 64 位读（低半在低地址）
impl<'a> Select<'a> for llvm::LoadOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        if !is_wide(&r.res) || !plain(r.ordering) {
            return false;
        }
        let Some(addr) = e.get(r.addr) else { return false };
        let lo = e.load64(addr, 0);
        let hi = e.load64(addr, 8);
        done(e, op, lo, hi)
    }
}

/// 存数：两次 64 位写
impl<'a> Select<'a> for llvm::StoreOp {
    fn select<'s, E: Isel<'s, 'a>>(&self, op: OpId, e: &mut E) -> bool
    where
        'a: 's,
    {
        let r = self;
        if !is_wide(e.rw().ssa().value(r.value).ty()) || !plain(r.ordering) {
            return false;
        }
        let (Some((lo, hi)), Some(addr)) = (e.pair(r.value), e.get(r.addr)) else { return false };
        e.store64(addr, 0, lo);
        e.store64(addr, 8, hi);
        e.rw().erase(op);
        true
    }
}

/// `ctlz` / `cttz`：两半各算，按高半（`ctlz`）/ 低半（`cttz`）是否为零选
fn count_zeros<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, x: ValueId, leading: bool) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some((a0, a1)) = e.pair(x) else { return false };
    let (first, second) = if leading { (a1, a0) } else { (a0, a1) };
    let n1 = if leading { e.clz(first) } else { e.ctz(first) };
    let n2 = if leading { e.clz(second) } else { e.ctz(second) };
    let n2 = e.add_imm(n2, 64);
    let z = e.zero();
    // 比较紧挨着条件选择（x86 的 `bsr` / `bsf`、减法都改标志）
    let f = e.test(first);
    let eq = cc(e).0;
    let lo = e.select(f, eq, n2, n1);
    done(e, op, lo, z)
}

/// `llvm::CountLeadingZerosOp`（`i128`）
pub(super) fn ctlz<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::CountLeadingZerosOp) -> bool {
    count_zeros(e, op, r.in_, true)
}

/// `llvm::CountTrailingZerosOp`（`i128`）
pub(super) fn cttz<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::CountTrailingZerosOp) -> bool {
    count_zeros(e, op, r.in_, false)
}

/// `bswap` / `bitreverse`：两半各自翻转后交换（目标没有翻转指令时不匹配）
fn reverse<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, x: ValueId, bytes: bool) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some((a0, a1)) = e.pair(x) else { return false };
    let (Some(lo), Some(hi)) = (e.reverse(a1, bytes), e.reverse(a0, bytes)) else { return false };
    done(e, op, lo, hi)
}

/// `llvm::ByteSwapOp`（`i128`）
pub(super) fn bswap<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::ByteSwapOp) -> bool {
    reverse(e, op, r.in_, true)
}

/// `llvm::BitReverseOp`（`i128`）
pub(super) fn bitreverse<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::BitReverseOp) -> bool {
    reverse(e, op, r.in_, false)
}

/// 浮点类型的库函数后缀与类
fn float(t: &Type<'_>) -> Option<(&'static str, Ret)> {
    match t {
        Type::Float(FloatKind::F32) => Some(("sf", Ret::F32)),
        Type::Float(FloatKind::F64) => Some(("df", Ret::F64)),
        _ => None,
    }
}

/// `i128` 转浮点：`__float{un,}ti{sf,df}`
fn int_to_fp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    if !is_wide(e.rw().ssa().value(arg).ty()) {
        return false;
    }
    let Some((sfx, c)) = float(res) else { return false };
    let un = if signed { "" } else { "un" };
    libcall(e, op, alloc::format!("__float{un}ti{sfx}"), &[arg], &[c])
}

/// `llvm::SIToFPOp`（`i128`）
pub(super) fn sitofp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::SIToFPOp) -> bool {
    int_to_fp(e, op, true, r.arg, &r.res)
}

/// `llvm::UIToFPOp`（`i128`）
pub(super) fn uitofp<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::UIToFPOp) -> bool {
    int_to_fp(e, op, false, r.arg, &r.res)
}

/// 浮点转 `i128`：`__fix{uns,}{sf,df}ti`
fn fp_to_int<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some((sfx, _)) = float(e.rw().ssa().value(arg).ty()) else { return false };
    let uns = if signed { "" } else { "uns" };
    libcall(e, op, alloc::format!("__fix{uns}{sfx}ti"), &[arg], &[Ret::X64, Ret::X64])
}

/// `llvm::FPToSIOp`（`i128`）
pub(super) fn fptosi<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::FPToSIOp) -> bool {
    fp_to_int(e, op, true, r.arg)
}

/// `llvm::FPToUIOp`（`i128`）
pub(super) fn fptoui<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::FPToUIOp) -> bool {
    fp_to_int(e, op, false, r.arg)
}

/// `uadd.sat`（`i128`）：带进位加，进位出（高半相加溢出或加低半进位后溢出）时两半都取全 1
pub(super) fn uadd_sat<'s, 'a: 's, E: Isel<'s, 'a>>(e: &mut E, op: OpId, r: &llvm::UAddSat) -> bool {
    if !wide_result(e.rw(), op) {
        return false;
    }
    let Some(((a0, a1), (b0, b1))) = operands(e, r.a, r.b) else { return false };
    let lo_cc = cc(e).2;
    let lo = e.add(a0, b0);
    let f = e.cmp(lo, a0);
    let c0 = e.setcc(f, lo_cc);
    let h = e.add(a1, b1);
    let f = e.cmp(h, a1);
    let c1 = e.setcc(f, lo_cc);
    let hi = e.add(h, c0);
    let f = e.cmp(hi, h);
    let c2 = e.setcc(f, lo_cc);
    let c = e.or(c1, c2);
    let m = e.neg(c);
    let lo = e.or(lo, m);
    let hi = e.or(hi, m);
    done(e, op, lo, hi)
}

/// 登记目标 `T` 的 `i128` 取数 / 存数（其余 `i128` 运算由各 op 的 [`Select`] 先试本文件的同名函数）
pub(crate) fn register<T: IselTarget>(t: &mut RuleTable) {
    t.add(SelectRule::<T, llvm::LoadOp>::new()).add(SelectRule::<T, llvm::StoreOp>::new());
}
