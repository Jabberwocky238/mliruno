//! `InstCombine`（`instcombine`）：llvm 方言整数运算的窥孔化简（LLVM InstCombine 的常用子集）。
//!
//! 用规范化的贪心驱动（折叠、改写、删死代码反复到不动点），另在它的规则表里登记下面的规则；`canonicalize` 本身不受影响
//! （上游的 llvm 方言没有这些折叠，fixture 要与 mlir-opt 一致）。只处理不超过 64 位的标量整数：
//! - 常量折叠：二元运算（除以 0、`sdiv` 溢出、移位量越界不折）、`icmp`、`select`、`zext` / `sext` / `trunc`。
//! - 恒等式：`x+0`、`x-0`、`x*1`、`x*0`、`x&0`、`x&-1`、`x|0`、`x|-1`、`x^0`、移位 0、`x/1`、`x%1`；`x-x`、`x^x` 为 0，`x&x`、`x|x` 为 `x`。
//! - 规范形：可交换运算的常量放右边；`x-C` → `x+(-C)`；乘 / 无符号除以 2 的幂 → 移位，无符号取余 2 的幂 → 与；
//!   `(x op C1) op C2` → `x op (C1 op C2)`（加、乘、与、或、异或；左移的移位量相加）。
//! - `icmp`：同一个值比、常量在左（换边换谓词）、`ult x, 0` / `uge x, 0`；`icmp ne/eq (zext i1 b), 0` → `b` / `!b`；
//!   `xor (icmp p a b), true`（`icmp` 只有这一个使用）→ 取反谓词。
//! - `select`：条件为常量、两边相同、`select c, true, false` → `c`、`select c, false, true` → `!c`。
//! - 字节铺满：`b | b << 8 | … | b << (w-8)`（b 只有低 8 位）→ `b * 0x0101…01`。
//! - 判空穿过 inbounds 的 gep：`ptrtoint (gep inbounds p, ..) == 0` → `ptrtoint p == 0`（同 LLVM foldGEPICmp）。
//! - 扩展与截断：`zext (trunc x)`（截掉的位已知是 0，如 cttz 的结果）→ `x`；`zext (zext x)`、`sext (sext x)` 合成一次；`trunc (zext/sext x)` 按宽度变成 `x` / 扩展 / 截断；`trunc (trunc x)`。
//! - 指针：`ptrtoint (llvm.mlir.zero)` → 0；`gep p[0]` → `p`；`gep (gep p[C1] : i8)[C2] : i8` → `gep p[C1+C2] : i8`；`bitcast` 到同类型、`bitcast (bitcast x)` 回到原类型。
//!
//! - 分支：见 `simplify_cfg`（常量条件、空转块、并入单前驱、统一的块参数等）。
//!
//! 运算的 `nsw` / `nuw` / `exact` 标记在改写出的新 op 上都不带（只会更保守）。

use super::simplify_cfg::nan_test;
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, OpId, Ty, TypeData, ValueId, Context, TypeTrait};
use mlirformat::{ApInt, Shaped, Const, Scalar};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate, IntegerOverflowFlags, LlvmPtr, LlvmArray};
use mlircontext::{At, StaticSingleAssignment};

use crate::consts::IrBuild;
use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// llvm 方言的窥孔化简
pub struct InstCombine {
    driver: Canonicalize,
}

impl Default for InstCombine {
    fn default() -> Self {
        Self::new()
    }
}

impl InstCombine {
    /// 登记了全部规则
    pub fn new() -> Self {
        let mut driver = Canonicalize::new();
        register(driver.rules_mut());
        Self { driver }
    }
}

impl<E: Executor + Sync> Pass<E> for InstCombine {
    fn name(&self) -> &str {
        "instcombine"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.driver.run((exec, cx), ssa, op)
    }
}

/// 低 `w` 位按有符号解释
const fn signed(v: u64, w: u32) -> i64 {
    if w >= 64 { v as i64 } else { ((v << (64 - w)) as i64) >> (64 - w) }
}

/// 用常量 `v` 替换 `op`
fn to_const(rw: &mut Rewriter<'_, '_>, op: OpId, w: u32, v: u64) -> bool {
    let ctx = rw.ctx();
    let c = rw.llvm_const_bits(ctx, w, v, At::Before(op));
    rw.replace(op, &[c]);
    true
}

/// 用已有的值替换 `op`
fn to_value(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId) -> bool {
    // 走不到的块里可以有用自己结果的 op（`%x = llvm.add %x, 0`）：换成自己不算化简
    if rw.ssa().op(op).results().contains(&v) {
        return false;
    }
    rw.replace(op, &[v]);
    true
}

/// 二元整数运算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
    UDiv,
    SDiv,
    URem,
    SRem,
}

impl Bin {
    const fn commutative(self) -> bool {
        matches!(self, Self::Add | Self::Mul | Self::And | Self::Or | Self::Xor)
    }

    /// 可结合（`(x op C1) op C2` 能合常量）
    const fn associative(self) -> bool {
        matches!(self, Self::Add | Self::Mul | Self::And | Self::Or | Self::Xor)
    }

    /// 常量运算；未定义（除以 0、溢出、移位越界）为 `None`
    fn eval(self, a: u64, b: u64, w: u32) -> Option<u64> {
        let (sa, sb) = (signed(a, w), signed(b, w));
        let r = match self {
            Self::Add => a.wrapping_add(b),
            Self::Sub => a.wrapping_sub(b),
            Self::Mul => a.wrapping_mul(b),
            Self::And => a & b,
            Self::Or => a | b,
            Self::Xor => a ^ b,
            Self::Shl if b < u64::from(w) => a << b,
            Self::LShr if b < u64::from(w) => a >> b,
            Self::AShr if b < u64::from(w) => (sa >> b) as u64,
            Self::UDiv if b != 0 => a / b,
            Self::URem if b != 0 => a % b,
            Self::SDiv if sb != 0 && !(sa == signed(1 << (w - 1), w) && sb == -1) => sa.wrapping_div(sb) as u64,
            Self::SRem if sb != 0 && !(sa == signed(1 << (w - 1), w) && sb == -1) => sa.wrapping_rem(sb) as u64,
            _ => return None,
        };
        Some(ApInt::low_bits(r, w))
    }
}

/// `i128` 常量（`llvm.mlir.constant`）的值
fn cint128(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<u128> {
    let ctx = ssa.ctx();
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    if !matches!(ctx.attr_data(c.value), AttrData::Int { .. } | AttrData::WideInt { .. }) {
        return None;
    }
    Some(ApInt::of_attr(ctx, c.value, ctx.int(128))?.bits())
}

/// 两个 `i128` 常量的运算（rustc 的移位量掩码 `and 64, 127` 等；LLVM 的 IRBuilder 当场折掉，这里补上）；
/// 未定义或不折的为 `None`
fn eval128(k: Bin, a: u128, b: u128) -> Option<u128> {
    Some(match k {
        Bin::Add => a.wrapping_add(b),
        Bin::Sub => a.wrapping_sub(b),
        Bin::Mul => a.wrapping_mul(b),
        Bin::And => a & b,
        Bin::Or => a | b,
        Bin::Xor => a ^ b,
        Bin::Shl if b < 128 => a << b,
        Bin::LShr if b < 128 => a >> b,
        Bin::AShr if b < 128 => (a.cast_signed() >> b).cast_unsigned(),
        Bin::UDiv if b != 0 => a / b,
        Bin::URem if b != 0 => a % b,
        _ => return None,
    })
}

/// 二元运算 `k`（`op` 为 `lhs k rhs`，结果类型 `res`）的化简
fn binary(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bin, lhs: ValueId, rhs: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    if matches!(ctx.ty_data(res), TypeData::Integer { width: 128, .. }) {
        let ty = res.clone();
        let k128 = |rw: &mut Rewriter<'_, '_>, v: u128| {
            let value = ctx.attr(AttrData::int((v.cast_signed()) as i128, Some(ty.clone())));
            let h_res = ty;
            let c = rw.create_value(&llvm::ConstantOp { value, res: h_res, ..Default::default() }, op);
            rw.replace(op, &[c]);
            true
        };
        let (ca, cb) = (cint128(rw.ssa(), lhs), cint128(rw.ssa(), rhs));
        if let (Some(a), Some(b)) = (ca, cb) {
            return eval128(k, a, b).is_some_and(|v| k128(rw, v));
        }
        // 常量放右边、恒等式（foldhash 把 u64 扩到 u128 时的 `shl 0`、`or 0`）
        if k.commutative() && ca.is_some() {
            rw.set_operand(op, 0, rhs);
            rw.set_operand(op, 1, lhs);
            return true;
        }
        let Some(c) = cb else { return false };
        return match (k, c) {
            (Bin::Add | Bin::Sub | Bin::Or | Bin::Xor | Bin::Shl | Bin::LShr | Bin::AShr, 0) => to_value(rw, op, lhs),
            (Bin::Mul | Bin::UDiv, 1) => to_value(rw, op, lhs),
            (Bin::Mul | Bin::And, 0) => k128(rw, 0),
            // (zext x) >> c，c 不小于 x 的位宽：0（u64 扩到 u128 后取高半）
            (Bin::LShr, c) => match rw.ssa().value(lhs).defining::<llvm::ZExtOp>().and_then(|z| cast_width(ctx, rw.ssa().value(z.arg).ty())) {
                Some(n) if c >= u128::from(n) => k128(rw, 0),
                _ => false,
            },
            _ => false,
        };
    }
    let Some(w) = ctx.scalar_int_width(res) else { return false };
    let (ca, cb) = (rw.ssa().const_u64(lhs), rw.ssa().const_u64(rhs));
    let ones = ApInt::low_bits(u64::MAX, w);
    if let (Some(a), Some(b)) = (ca, cb) {
        return match k.eval(a, b, w) {
            Some(v) => to_const(rw, op, w, v),
            None => false,
        };
    }
    // 常量放右边
    if k.commutative() && ca.is_some() {
        rw.set_operand(op, 0, rhs);
        rw.set_operand(op, 1, lhs);
        return true;
    }
    if lhs == rhs {
        match k {
            Bin::Sub | Bin::Xor => return to_const(rw, op, w, 0),
            Bin::And | Bin::Or => return to_value(rw, op, lhs),
            _ => {}
        }
    }
    let Some(c) = cb else { return false };
    match (k, c) {
        (Bin::Add | Bin::Sub | Bin::Or | Bin::Xor | Bin::Shl | Bin::LShr | Bin::AShr, 0) => return to_value(rw, op, lhs),
        (Bin::Mul | Bin::UDiv | Bin::SDiv, 1) => return to_value(rw, op, lhs),
        (Bin::Mul | Bin::And, 0) | (Bin::URem | Bin::SRem, 1) => return to_const(rw, op, w, 0),
        (Bin::And, x) if x == ones => return to_value(rw, op, lhs),
        (Bin::Or, x) if x == ones => return to_const(rw, op, w, ones),
        (Bin::SDiv, x) if x == ones && w > 1 => {
            // x / -1 → 0 - x（`INT_MIN / -1` 本就未定义）
            let z = rw.llvm_const_bits(ctx, w, 0, At::Before(op));
            return rw.replace_with(op, &llvm::SubOp { lhs: z, rhs: lhs, res: res.clone(), ..Default::default() });
        }
        _ => {}
    }
    let ty = res.clone();
    // x - C → x + (-C)
    if k == Bin::Sub {
        let n = rw.llvm_const_bits(ctx, w, ApInt::low_bits(c.wrapping_neg(), w), At::Before(op));
        return rw.replace_with(op, &llvm::AddOp { lhs, rhs: n, res: ty, ..Default::default() });
    }
    // 2 的幂：乘 → 左移、无符号除 → 逻辑右移、无符号取余 → 与
    if c.is_power_of_two() && w > 1 {
        let s = u64::from(c.trailing_zeros());
        match k {
            Bin::Mul => {
                let n = rw.llvm_const_bits(ctx, w, s, At::Before(op));
                return rw.replace_with(op, &llvm::ShlOp { lhs, rhs: n, res: ty, ..Default::default() });
            }
            Bin::UDiv => {
                let n = rw.llvm_const_bits(ctx, w, s, At::Before(op));
                return rw.replace_with(op, &llvm::LShrOp { lhs, rhs: n, res: ty, ..Default::default() });
            }
            Bin::URem => {
                let n = rw.llvm_const_bits(ctx, w, c - 1, At::Before(op));
                return rw.replace_with(op, &llvm::AndOp { lhs, rhs: n, res: ty, ..Default::default() });
            }
            _ => {}
        }
    }
    // (x op C1) op C2 → x op (C1 op C2)
    if let Some((x, c1)) = inner(rw.ssa(), k, lhs) {
        let merged = if k == Bin::Shl {
            let s = c1 + c;
            if s >= u64::from(w) {
                return false;
            }
            s
        } else if k.associative() {
            match k.eval(c1, c, w) {
                Some(v) => v,
                None => return false,
            }
        } else {
            return false;
        };
        let n = rw.llvm_const_bits(ctx, w, merged, At::Before(op));
        // 外层带 nsw / nuw 时不能原样留着：里层没有同样的保证，`x op (C1 op C2)` 可以溢出而原式不溢出
        // （i8：(x + 74) +nsw 89，x = -116 时原式是 47，合并后 -116 +nsw -93 是 poison）。两层都带 nuw 的加、乘留 nuw，
        // 其余标记去掉（Lean：scripts/verify/Fix.lean 的 fix_*_drop / fix_*_keep_nuw）。没有标记的照旧原地改，产物不变
        let outer = overflow_of(rw.ssa(), op);
        if !outer.is_empty() {
            let inner_op = rw.ssa().value(lhs).defining_op();
            let both_nuw = matches!(k, Bin::Add | Bin::Mul) && outer.contains(IntegerOverflowFlags::nuw) && inner_op.is_some_and(|d| overflow_of(rw.ssa(), d).contains(IntegerOverflowFlags::nuw));
            let keep = if both_nuw { IntegerOverflowFlags::nuw } else { IntegerOverflowFlags::none };
            if keep != outer {
                let res = ty;
                return match k {
                    Bin::Add => rw.replace_with(op, &llvm::AddOp { lhs: x, rhs: n, overflow_flags: keep, res, ..Default::default() }),
                    Bin::Mul => rw.replace_with(op, &llvm::MulOp { lhs: x, rhs: n, overflow_flags: keep, res, ..Default::default() }),
                    Bin::Shl => rw.replace_with(op, &llvm::ShlOp { lhs: x, rhs: n, overflow_flags: keep, res, ..Default::default() }),
                    _ => false,
                };
            }
        }
        rw.set_operand(op, 0, x);
        rw.set_operand(op, 1, n);
        return true;
    }
    false
}

/// `op` 的溢出标记（add / sub / mul / shl 才有；其余为空）
fn overflow_of(ssa: &StaticSingleAssignment<'_>, op: OpId) -> IntegerOverflowFlags {
    let o = ssa.op(op);
    if let Some(a) = o.get::<llvm::AddOp>() {
        return a.overflow_flags;
    }
    if let Some(a) = o.get::<llvm::MulOp>() {
        return a.overflow_flags;
    }
    if let Some(a) = o.get::<llvm::ShlOp>() {
        return a.overflow_flags;
    }
    o.get::<llvm::SubOp>().map_or(IntegerOverflowFlags::none, |a| a.overflow_flags)
}

/// `v` = zext(load i8 addr)（非 volatile、非原子）：（读 op，地址）
fn zext_byte_load(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(OpId, ValueId)> {
    let ctx = ssa.ctx();
    let z = ssa.value(v).defining::<llvm::ZExtOp>()?;
    let lo = ssa.value(z.arg).defining_op()?;
    let l = ssa.op(lo).get::<llvm::LoadOp>()?;
    (ctx.scalar_int_width(l.res) == Some(8) && !l.volatile_ && l.ordering.is_none()).then_some((lo, l.addr))
}

/// gep 地址的（基址，下标）：只有一个动态下标、元素一个字节
fn byte_gep(ssa: &StaticSingleAssignment<'_>, p: ValueId) -> Option<(ValueId, ValueId)> {
    let ctx = ssa.ctx();
    let g = ssa.value(p).defining::<llvm::GEPOp>()?;
    let [i] = g.dynamic_indices.as_slice() else { return None };
    let AttrData::Type(t) = ctx.attr_data(g.elem_type) else { return None };
    (crate::layout::size_of(ctx, &crate::layout::LlvmLayout::<crate::layout::P64>::new(), *t) == Some(1)).then_some((g.base, *i))
}

/// `p` = `getelementptr base[n]`，只有一个下标：（基址，下标，元素字节数，带不带 `nuw`）
fn scaled_gep(ssa: &StaticSingleAssignment<'_>, p: ValueId) -> Option<(ValueId, ValueId, u64, bool)> {
    let ctx = ssa.ctx();
    let g = ssa.value(p).defining::<llvm::GEPOp>()?;
    let ([n], AttrData::DenseArray { values, .. }, AttrData::Type(t)) = (g.dynamic_indices.as_slice(), ctx.attr_data(g.raw_constant_indices), ctx.attr_data(g.elem_type)) else { return None };
    if values.len() != 1 {
        return None;
    }
    let s = crate::layout::size_of(ctx, &crate::layout::LlvmLayout::<crate::layout::P64>::new(), *t)?;
    Some((g.base, *n, s, g.no_wrap_flags.and_then(|a| ctx.attr_data(a).as_i64()).is_some_and(|b| b & 4 != 0)))
}

/// `a | b` 是相邻两字节小端拼成的 16 位数（`zext(load p) | zext(load p+1) << 8`，两边次序任意），两次读与 or 在同一块、
/// 第一次读到 or 之间没有可能写内存的 op：返回 p
fn adjacent_bytes(ssa: &StaticSingleAssignment<'_>, or: OpId, a: ValueId, b: ValueId) -> Option<ValueId> {
    for (x, y) in [(a, b), (b, a)] {
        let Some((l0, p0)) = zext_byte_load(ssa, x) else { continue };
        let Some(sh) = ssa.value(y).defining::<llvm::ShlOp>() else { continue };
        if ssa.const_u64(sh.rhs) != Some(8) {
            continue;
        }
        let Some((l1, p1)) = zext_byte_load(ssa, sh.lhs) else { continue };
        let next = match (byte_gep(ssa, p0), byte_gep(ssa, p1)) {
            (Some((b0, i0)), Some((b1, i1))) => b0 == b1 && (crate::analysis::offset_from(ssa, i1, i0) == Some(1) || crate::analysis::offset_from(ssa, i0, i1) == Some(u64::MAX)),
            _ => false,
        };
        if !next {
            continue;
        }
        let blk = ssa.op(or).parent_block();
        if ssa.op(l0).parent_block() != blk || ssa.op(l1).parent_block() != blk {
            continue;
        }
        let Some(blk) = blk else { continue };
        // 从先读的那次到 or 之间不能有写
        let ops: Vec<OpId> = ssa.block(blk).ops().collect();
        let (Some(i0), Some(i1), Some(io)) = (ops.iter().position(|&o| o == l0), ops.iter().position(|&o| o == l1), ops.iter().position(|&o| o == or)) else { continue };
        let first = i0.min(i1);
        if first > io {
            continue;
        }
        let writes = ops[first..io].iter().any(|&o| {
            let x = ssa.op(o);
            let n = x.name();
            x.is::<llvm::StoreOp>() || x.is::<llvm::CallOp>() || n.contains("intr") || n.contains("atomic") || n.contains("fence") || n.contains("cmpxchg") || n.contains("inline_asm")
        });
        if writes {
            continue;
        }
        return Some(p0);
    }
    None
}

/// `v` 由同种运算 `k` 与常量算出：（另一个操作数，常量）
fn inner(ssa: &StaticSingleAssignment<'_>, k: Bin, v: ValueId) -> Option<(ValueId, u64)> {
    let def = ssa.value(v).defining_op()?;
    let (l, r) = match k {
        Bin::Add => ssa.op(def).get::<llvm::AddOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Mul => ssa.op(def).get::<llvm::MulOp>().map(|o| (o.lhs, o.rhs)),
        Bin::And => ssa.op(def).get::<llvm::AndOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Or => ssa.op(def).get::<llvm::OrOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Xor => ssa.op(def).get::<llvm::XOrOp>().map(|o| (o.lhs, o.rhs)),
        Bin::Shl => ssa.op(def).get::<llvm::ShlOp>().map(|o| (o.lhs, o.rhs)),
        _ => None,
    }?;
    // 不可达的块里可以有 `%a = add %a, C` 这种自己用自己的值：拿它合并后还是它自己，每轮再并一次，常数无限涨（strs probe）
    if l == v {
        return None;
    }
    Some((l, ssa.const_u64(r)?))
}

/// llvm.add
struct Add;

impl<'a> Rule<'a> for Add {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::Add, r.lhs, r.rhs, res)
    }
}

/// llvm.sub
struct Sub;

impl<'a> Rule<'a> for Sub {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // ptrtoint (p + a) - ptrtoint (p + b) → a - b
        if let (Some(x), Some(y), Some(w)) = (rw.ssa().value(r.lhs).defining::<llvm::PtrToIntOp>(), rw.ssa().value(r.rhs).defining::<llvm::PtrToIntOp>(), ctx.scalar_int_width(r.res)) {
            let (ba, oa) = crate::analysis::decompose(rw.ssa(), x.arg);
            let (bb, ob) = crate::analysis::decompose(rw.ssa(), y.arg);
            if ba == bb {
                return to_const(rw, op, w, ApInt::low_bits(oa.wrapping_sub(ob) as u64, w));
            }
            // ptrtoint (p + n·s) - ptrtoint p → n·s（同 LLVM OptimizePointerDifference）：切片 `as_ptr_range` / 迭代器的 `end - start`、
            // 尾段 `&buf[k..]` 的长度直接用下标算，不用先加再减
            if oa == ob
                && let Some((base, n, s, nuw)) = scaled_gep(rw.ssa(), ba)
                && base == bb
                && ctx.scalar_int_width(rw.ssa().value(n).ty()) == Some(w)
            {
                if s == 1 {
                    return to_value(rw, op, n);
                }
                if s.is_power_of_two() {
                    let k = rw.llvm_const_bits(ctx, w, u64::from(s.trailing_zeros()), At::Before(op));
                    let overflow_flags = if nuw { IntegerOverflowFlags::nuw } else { IntegerOverflowFlags::none };
                    return rw.replace_with(op, &llvm::ShlOp { lhs: n, rhs: k, overflow_flags, res: r.res, ..Default::default() });
                }
            }
        }
        // (x + y) - x → y、(x + y) - y → x（切片 `s[i..i + N]` 的长度：省下后面逐字节的边界检查）
        if let Some(a) = rw.ssa().value(r.lhs).defining::<llvm::AddOp>() {
            if a.lhs == r.rhs {
                return to_value(rw, op, a.rhs);
            }
            if a.rhs == r.rhs {
                return to_value(rw, op, a.lhs);
            }
        }
        let res = r.res.clone();
        binary(rw, op, Bin::Sub, r.lhs, r.rhs, res)
    }
}

/// llvm.mul
struct Mul;

impl<'a> Rule<'a> for Mul {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::Mul, r.lhs, r.rhs, res)
    }
}

/// llvm.and
struct And;

impl<'a> Rule<'a> for And {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if let Some(c) = nan_pair(rw.ssa(), r.lhs, r.rhs, false) {
            return rw.replace_with(op, &c);
        }
        if let Some(v) = implied_pair(rw.ssa(), r.lhs, r.rhs, ICmpPredicate::Eq) {
            return to_value(rw, op, v);
        }
        if let Some(v) = bound_pair(rw.ssa(), r.lhs, r.rhs, true) {
            return to_value(rw, op, v);
        }
        if let Some((x, k, w)) = sign_range_pair(rw.ssa(), r.lhs, r.rhs, true)
        {
            let rhs = rw.llvm_const_bits(ctx, w, k, At::Before(op));
            return rw.replace_with(op, &llvm::ICmpOp { lhs: x, rhs, predicate: ICmpPredicate::Sge, res: mlircontext::Ty::I1, ..Default::default() });
        }
        // 两边是同一个比较（同谓词、同操作数的两条 icmp）：取一边
        if let (Some(a), Some(b)) = (rw.ssa().value(r.lhs).defining::<llvm::ICmpOp>(), rw.ssa().value(r.rhs).defining::<llvm::ICmpOp>())
            && a.predicate == b.predicate
            && a.lhs == b.lhs
            && a.rhs == b.rhs
        {
            return to_value(rw, op, r.lhs);
        }
        // 区间判断：(x ≥u C1) && (x ≤u C2) → (x - C1) <u (C2 - C1 + 1)（同 LLVM foldAndOfICmps 的区间合并；serde_json 判数字
        // `b'0' <= c && c <= b'9'` 成一次比较）
        if ctx.scalar_int_width(r.res) == Some(1)
            && let Some((x, lo, hi, w)) = range_of_and(rw.ssa(), r.lhs, r.rhs)
        {
            let ty = rw.ssa().value(x).ty();
            let lo_c = rw.llvm_const_bits(ctx, w, lo, At::Before(op));
            let d = rw.create_value(&llvm::SubOp { lhs: x, rhs: lo_c, res: ty, ..Default::default() }, op);
            let n = rw.llvm_const_bits(ctx, w, ApInt::low_bits(hi.wrapping_sub(lo).wrapping_add(1), w), At::Before(op));
            return rw.replace_with(op, &llvm::ICmpOp { lhs: d, rhs: n, predicate: ICmpPredicate::Ult, res: mlircontext::Ty::I1, ..Default::default() });
        }
        if let Some(w) = ctx.scalar_int_width(r.res).filter(|&w| w <= 64) {
            let ssa = rw.ssa();
            let undef = |v: ValueId| ssa.value(v).defining::<llvm::UndefOp>().is_some() || ssa.value(v).defining::<llvm::PoisonOp>().is_some();
            // and undef, x → 0（同 LLVM：undef 取 0）
            if undef(r.lhs) || undef(r.rhs) {
                return to_const(rw, op, w, 0);
            }
            // 已知位（同 LLVM SimplifyDemandedBits 的这一小块）：x 可能为 1 的位都在掩码里，and 多余；都在掩码外，结果是 0。
            // sroa 整数加宽写出的逐字节插入 and(上一步, ~字节) | (zext 字节 << 8j) 由此化成 or 树，读合并再合成一次宽读
            for (x, c) in [(r.lhs, r.rhs), (r.rhs, r.lhs)] {
                let Some(c) = ssa.const_u64(c) else { continue };
                let ones = maybe_one(ssa, x, w, MAYBE_ONE_DEPTH);
                if ones & !c & ApInt::low_bits(u64::MAX, w) == 0 {
                    return to_value(rw, op, x);
                }
                if ones & c == 0 {
                    return to_const(rw, op, w, 0);
                }
                // and(or(y, z), C)，z 可能为 1 的位都在 C 里：and 推到 y 上——or(and(y, C), z)（同 LLVM SimplifyDemandedBits 对 or 的处理）。
                // 循环里逐字节写满的 [u8; N]（from_be_bytes / from_le_bytes）：上一圈的字被一层层掩码清光，推到底变成 and(上一圈, 0) = 0
                let Some(o) = ssa.value(x).defining::<llvm::OrOp>() else { continue };
                if ssa.value(x).uses().len() != 1 {
                    continue;
                }
                for (y, z) in [(o.lhs, o.rhs), (o.rhs, o.lhs)] {
                    if maybe_one(ssa, z, w, MAYBE_ONE_DEPTH) & !c & ApInt::low_bits(u64::MAX, w) == 0 && ssa.const_u64(y).is_none() {
                        let cv = if x == r.lhs { r.rhs } else { r.lhs };
                        let na = rw.create_value(&llvm::AndOp { lhs: y, rhs: cv, res: r.res, ..Default::default() }, op);
                        return rw.replace_with(op, &llvm::OrOp { lhs: na, rhs: z, res: r.res, ..Default::default() });
                    }
                }
            }
            // 所需位穿过 and / or 树（同 LLVM SimplifyDemandedBits 穿过 xor 常量）：树里的 xor(y, K) 在所需位上 K 全是 1 就是 ~y、
            // 全是 0 就是 y。serde_json 的 SWAR（每字节只要 bit7）：~(x ^ 0x22…) 与 ~(x ^ 0x5c…) 都成 ~x，再提公因式成一条 bic
            for (x, c) in [(r.lhs, r.rhs), (r.rhs, r.lhs)] {
                let Some(c) = ssa.const_u64(c) else { continue };
                if let Some((user, i, y, flip)) = demanded_xor(ssa, x, ApInt::low_bits(c, w), w, DEMANDED_DEPTH) {
                    let v = if flip {
                        let ones = rw.llvm_const_bits(ctx, w, ApInt::low_bits(u64::MAX, w), At::Before(user));
                        rw.create_value(&llvm::XOrOp { lhs: y, rhs: ones, res: r.res, ..Default::default() }, user)
                    } else {
                        y
                    };
                    rw.set_operand(user, i, v);
                    return true;
                }
            }
        }
        let res = r.res.clone();
        binary(rw, op, Bin::And, r.lhs, r.rhs, res)
    }
}

/// [`demanded_xor`] 往下看的层数
const DEMANDED_DEPTH: u32 = 6;

/// `v` 只有 `d` 里的位有人要：沿只此一处用的 and / or 往下找可化简的 `xor(y, K)`（K 常量，不是全 1）——所需位上 K 全是 1
/// （换成 `~y`，flip）或全是 0（换成 `y`）。给出（用它的 op，操作数下标，y，flip）
fn demanded_xor(ssa: &StaticSingleAssignment<'_>, v: ValueId, d: u64, w: u32, depth: u32) -> Option<(OpId, usize, ValueId, bool)> {
    if depth == 0 || d == 0 || ssa.value(v).uses().len() != 1 {
        return None;
    }
    let o = ssa.value(v).defining_op()?;
    let kids: Vec<(ValueId, u64)> = if let Some(a) = ssa.op(o).get::<llvm::AndOp>() {
        match (ssa.const_u64(a.lhs), ssa.const_u64(a.rhs)) {
            (_, Some(k)) => alloc::vec![(a.lhs, d & k)],
            (Some(k), _) => alloc::vec![(a.rhs, d & k)],
            _ => alloc::vec![(a.lhs, d), (a.rhs, d)],
        }
    } else if let Some(x) = ssa.op(o).get::<llvm::OrOp>() {
        alloc::vec![(x.lhs, d), (x.rhs, d)]
    } else {
        return None;
    };
    for (i, (k, dk)) in kids.into_iter().enumerate() {
        if let Some(x) = ssa.value(k).defining::<llvm::XOrOp>()
            && ssa.value(k).uses().len() == 1
        {
            for (y, kc) in [(x.lhs, x.rhs), (x.rhs, x.lhs)] {
                let Some(kc) = ssa.const_u64(kc) else { continue };
                let kc = ApInt::low_bits(kc, w);
                if kc == ApInt::low_bits(u64::MAX, w) {
                    continue;
                }
                let idx = ssa.op(o).operands().iter().position(|&z| z == k).unwrap_or(i);
                if kc & dk == dk {
                    return Some((o, idx, y, true));
                }
                if kc & dk == 0 {
                    return Some((o, idx, y, false));
                }
            }
        }
        if let Some(hit) = demanded_xor(ssa, k, dk, w, depth - 1) {
            return Some(hit);
        }
    }
    None
}

/// 块参数 `v` 在每条进来的边上都不为 0：传进来的是非零常量、`v` 自己（循环里原样传回）、或这条边由 `cond_br` 的条件
/// 保证不为 0（`x == 0` 的假边上传 x；`a == b` 的假边上传 a - b / b - a；`ne` 的真边同理）
fn nonzero_arg(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    let mlircontext::Def::Arg(b, i) = ssa.value(v).def() else { return false };
    let i = i as usize;
    let preds = ssa.block(b).preds();
    if preds.is_empty() {
        return false;
    }
    preds.iter().all(|u| {
        let t = u.op;
        let (x, cond) = if let Some(br) = ssa.op(t).get::<llvm::BrOp>() {
            (br.dest_operands.get(i).copied(), None)
        } else if let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() {
            if cb.true_dest == cb.false_dest {
                return false;
            }
            if u.index == 0 { (cb.true_dest_operands.get(i).copied(), Some((cb.condition, true))) } else { (cb.false_dest_operands.get(i).copied(), Some((cb.condition, false))) }
        } else {
            return false;
        };
        let Some(x) = x else { return false };
        if x == v || ssa.const_u64(x).is_some_and(|k| k != 0) {
            return true;
        }
        let Some((c, taken)) = cond else { return false };
        let Some(c) = ssa.value(c).defining::<llvm::ICmpOp>() else { return false };
        // 这条边上 c.lhs ≠ c.rhs
        let differ = (c.predicate == ICmpPredicate::Eq && !taken) || (c.predicate == ICmpPredicate::Ne && taken);
        if !differ {
            return false;
        }
        if (x == c.lhs && ssa.const_u64(c.rhs) == Some(0)) || (x == c.rhs && ssa.const_u64(c.lhs) == Some(0)) {
            return true;
        }
        ssa.value(x).defining::<llvm::SubOp>().is_some_and(|s| (s.lhs == c.lhs && s.rhs == c.rhs) || (s.lhs == c.rhs && s.rhs == c.lhs))
    })
}

/// [`low_zeros`] 往下看的层数
const LOW_ZERO_DEPTH: u32 = 8;

/// w 位的 `v` 已知为 0 的最低位数：常量、and 常量、add / sub（两边取小）、shl 常量、mul 常量；块参数看每条进来的边
/// （`assume` 里的块参数当作已满足，归纳：循环里 rem = rem - 8 自己传回自己）
fn low_zeros(ssa: &StaticSingleAssignment<'_>, v: ValueId, w: u32, assume: &mut Vec<(ValueId, u32)>, depth: u32) -> u32 {
    if let Some(c) = ssa.const_u64(v) {
        let c = ApInt::low_bits(c, w);
        return if c == 0 { w } else { c.trailing_zeros().min(w) };
    }
    if let Some(&(_, k)) = assume.iter().find(|(a, _)| *a == v) {
        return k;
    }
    if depth == 0 {
        return 0;
    }
    if let mlircontext::Def::Arg(b, i) = ssa.value(v).def() {
        let i = i as usize;
        let preds = ssa.block(b).preds();
        if preds.is_empty() {
            return 0;
        }
        // 先取入口那些边（不经过自己的）的最小值作假设，再验证每条边都至少这么多
        let incoming: Vec<ValueId> = preds
            .iter()
            .filter_map(|u| {
                let t = u.op;
                if let Some(br) = ssa.op(t).get::<llvm::BrOp>() {
                    br.dest_operands.get(i).copied()
                } else if let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() {
                    if u.index == 0 { cb.true_dest_operands.get(i).copied() } else { cb.false_dest_operands.get(i).copied() }
                } else {
                    None
                }
            })
            .collect();
        if incoming.len() != preds.len() {
            return 0;
        }
        let mut k = w;
        assume.push((v, w));
        for &x in &incoming {
            // 第一轮：以"自己有 w 个"为假设求各边
            k = k.min(low_zeros(ssa, x, w, assume, depth - 1));
            if k == 0 {
                break;
            }
        }
        assume.pop();
        if k == 0 {
            return 0;
        }
        // 第二轮：以 k 为假设验证
        assume.push((v, k));
        let ok = incoming.iter().all(|&x| low_zeros(ssa, x, w, assume, depth - 1) >= k);
        assume.pop();
        return if ok { k } else { 0 };
    }
    let Some(d) = ssa.value(v).defining_op() else { return 0 };
    let op = ssa.op(d);
    let mut lz = |x: ValueId| low_zeros(ssa, x, w, assume, depth - 1);
    if let Some(a) = op.get::<llvm::AndOp>() {
        return lz(a.lhs).max(lz(a.rhs));
    }
    if let Some(a) = op.get::<llvm::AddOp>() {
        return lz(a.lhs).min(lz(a.rhs));
    }
    if let Some(a) = op.get::<llvm::SubOp>() {
        // x - (x & (2^k - 1))：低 k 位清掉（chunks_exact 的 n - n % 8）
        if let Some(m) = ssa.value(a.rhs).defining::<llvm::AndOp>()
            && let Some(c) = [(m.lhs, m.rhs), (m.rhs, m.lhs)].iter().find(|(x, _)| *x == a.lhs).and_then(|&(_, c)| ssa.const_u64(c))
            && (ApInt::low_bits(c, w).wrapping_add(1)).is_power_of_two()
        {
            return ApInt::low_bits(c, w).wrapping_add(1).trailing_zeros().min(w);
        }
        return lz(a.lhs).min(lz(a.rhs));
    }
    if let Some(a) = op.get::<llvm::ShlOp>() {
        return ssa.const_u64(a.rhs).map_or(0, |k| (lz(a.lhs) as u64 + k).min(u64::from(w)) as u32);
    }
    if let Some(a) = op.get::<llvm::MulOp>() {
        return (lz(a.lhs) + lz(a.rhs)).min(w);
    }
    0
}

/// `a && b` 是同一个 x 的闭区间 [lo, hi]（无符号，`x ≥u lo` / `x >u lo-1` 与 `x ≤u hi` / `x <u hi+1`，两边次序任意）：
/// 给出（x, lo, hi, 宽度）；lo ≤ hi、且 [lo, hi] 不是整个值域
fn range_of_and(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId) -> Option<(ValueId, u64, u64, u32)> {
    let ctx = ssa.ctx();
    let bound = |v: ValueId| -> Option<(ValueId, Option<u64>, Option<u64>, u32)> {
        let c = ssa.value(v).defining::<llvm::ICmpOp>()?;
        if ssa.value(v).uses().len() != 1 {
            return None;
        }
        let w = ctx.scalar_int_width(ssa.value(c.lhs).ty()).filter(|&w| w <= 64)?;
        let k = ApInt::low_bits(ssa.const_u64(c.rhs)?, w);
        let max = ApInt::low_bits(u64::MAX, w);
        match c.predicate {
            ICmpPredicate::Uge => Some((c.lhs, Some(k), None, w)),
            ICmpPredicate::Ugt if k < max => Some((c.lhs, Some(k + 1), None, w)),
            ICmpPredicate::Ule => Some((c.lhs, None, Some(k), w)),
            ICmpPredicate::Ult if k > 0 => Some((c.lhs, None, Some(k - 1), w)),
            _ => None,
        }
    };
    let (xa, la, ha, wa) = bound(a)?;
    let (xb, lb, hb, wb) = bound(b)?;
    if xa != xb || wa != wb {
        return None;
    }
    let lo = la.or(lb)?;
    let hi = ha.or(hb)?;
    if la.is_some() == lb.is_some() || lo > hi || (lo == 0 && hi == ApInt::low_bits(u64::MAX, wa)) {
        return None;
    }
    Some((xa, lo, hi, wa))
}

/// `v` 是 `~x`（`xor x, -1`）时的 `x`
fn not_of(ssa: &StaticSingleAssignment<'_>, v: ValueId, w: u32) -> Option<ValueId> {
    let x = ssa.value(v).defining::<llvm::XOrOp>()?;
    [(x.lhs, x.rhs), (x.rhs, x.lhs)].into_iter().find(|&(_, c)| ssa.const_u64(c).map(|c| ApInt::low_bits(c, w)) == Some(ApInt::low_bits(u64::MAX, w))).map(|(y, _)| y)
}

/// [`maybe_one`] 看的层数：u64::from_le_bytes 的 8 字节 or 树（7 层 or + shl + zext）连同 sroa 插入的 and 掩码要看到底
const MAYBE_ONE_DEPTH: u32 = 10;

/// `w` 位的值 `v` 可能为 1 的位（看 `depth` 层：常量、zext、常量移位、and、or；其余都可能为 1）。zext 不必再往下看就知道高位是 0
fn maybe_one(ssa: &StaticSingleAssignment<'_>, v: ValueId, w: u32, depth: u32) -> u64 {
    let ctx = ssa.ctx();
    let all = ApInt::low_bits(u64::MAX, w);
    if let Some(c) = ssa.const_u64(v) {
        return ApInt::low_bits(c, w);
    }
    let Some(o) = ssa.value(v).defining_op() else { return all };
    let op = ssa.op(o);
    if let Some(z) = op.get::<llvm::ZExtOp>() {
        return match ctx.scalar_int_width(ssa.value(z.arg).ty()) {
            Some(n) if n < w && depth == 0 => ApInt::low_bits(u64::MAX, n),
            Some(n) if n < w => maybe_one(ssa, z.arg, n, depth - 1) & ApInt::low_bits(u64::MAX, n),
            _ => all,
        };
    }
    // 数位的内建函数：结果不超过位宽 w，只有表示 w 要的低几位可能为 1（i64 的 cttz 只用低 7 位）
    if op.is::<llvm::CountTrailingZerosOp>() || op.is::<llvm::CountLeadingZerosOp>() || op.is::<llvm::CtPopOp>() {
        return ApInt::low_bits(u64::MAX, 64 - u64::from(w).leading_zeros()) & all;
    }
    if depth == 0 {
        return all;
    }
    if let Some(x) = op.get::<llvm::ShlOp>() {
        return match ssa.const_u64(x.rhs) {
            Some(k) if k < u64::from(w) => (maybe_one(ssa, x.lhs, w, depth - 1) << k) & all,
            _ => all,
        };
    }
    if let Some(x) = op.get::<llvm::LShrOp>() {
        return match ssa.const_u64(x.rhs) {
            Some(k) if k < u64::from(w) => maybe_one(ssa, x.lhs, w, depth - 1) >> k,
            _ => all,
        };
    }
    if let Some(x) = op.get::<llvm::AndOp>() {
        return maybe_one(ssa, x.lhs, w, depth - 1) & maybe_one(ssa, x.rhs, w, depth - 1);
    }
    if let Some(x) = op.get::<llvm::OrOp>() {
        return maybe_one(ssa, x.lhs, w, depth - 1) | maybe_one(ssa, x.rhs, w, depth - 1);
    }
    all
}

/// `op`（w 位的 or 树）是否把同一个字节 `b`（只有低 8 位可能为 1）按 `b | b << 8 | … | b << (w - 8)` 铺满：是则给出 `b`
fn byte_splat(ssa: &StaticSingleAssignment<'_>, op: OpId, w: u32) -> Option<ValueId> {
    if w < 16 || w % 8 != 0 {
        return None;
    }
    let n = (w / 8) as usize;
    let mut leaves = Vec::new();
    let mut stack = alloc::vec![ssa.op(op).results()[0]];
    while let Some(v) = stack.pop() {
        if leaves.len() > n {
            return None;
        }
        match ssa.value(v).defining::<llvm::OrOp>() {
            Some(o) => stack.extend([o.lhs, o.rhs]),
            None => leaves.push(v),
        }
    }
    if leaves.len() != n {
        return None;
    }
    let mut seen = alloc::vec![false; n];
    let mut base = None;
    for v in leaves {
        let (b, k) = match ssa.value(v).defining::<llvm::ShlOp>() {
            Some(s) => (s.lhs, ssa.const_u64(s.rhs)?),
            None => (v, 0),
        };
        if k % 8 != 0 || k >= u64::from(w) || core::mem::replace(&mut seen[(k / 8) as usize], true) || *base.get_or_insert(b) != b {
            return None;
        }
    }
    let b = base?;
    (maybe_one(ssa, b, w, MAYBE_ONE_DEPTH) & !0xff == 0).then_some(b)
}

/// 铺满取出的一道：`shufflevector (insertelement poison, (extractelement V, k), 0), _, [0, …]` 而结果与 V 同型
/// → `shufflevector V, V, [k, …]`（同 LLVM instcombine；选指令成 dup v.4s, v.s[k]）——SLP 把循环携带的行向量化后，
/// 循环头里每个 m[i][k] 先逐道取出再铺满（matmul4 原来每个 ext + dup 两条）
struct SplatOfExtract;

impl<'a> Rule<'a> for SplatOfExtract {
    type Root = llvm::ShuffleVectorOp;

    fn rewrite(&self, r: &llvm::ShuffleVectorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let AttrData::DenseArray { values, .. } = ctx.attr_data(r.mask) else { return false };
        if values.is_empty() || !values.iter().all(|&v| v == 0) {
            return false;
        }
        let Some(ins) = ssa.value(r.v1).defining::<llvm::InsertElementOp>() else { return false };
        if ssa.const_u64(ins.position) != Some(0) {
            return false;
        }
        let Some(ext) = ssa.value(ins.value).defining::<llvm::ExtractElementOp>() else { return false };
        let Some(k) = ssa.const_u64(ext.position) else { return false };
        if ssa.value(ext.vector).ty() != r.res {
            return false;
        }
        let lanes = crate::layout::fixed_vector(ctx, r.res).map_or(0, |(n, _)| n);
        if k >= lanes {
            return false;
        }
        let mask = AttrData::DenseArray { elem: Ty::I32, values: values.iter().map(|_| k as i64).collect() };
        let v = ext.vector;
        rw.replace_with(op, &llvm::ShuffleVectorOp { v1: v, v2: v, mask: ctx.attr(mask), res: r.res, ..Default::default() })
    }
}

/// 同一个标量逐道填满整个向量的 insertelement 链（每一环只给下一环用）
/// 换成放进第 0 道再全 0 掩码铺满（同 LLVM InstCombine 的 foldInsSequenceIntoSplat），选指令出一条 `dup`。zmij 的
/// `vdupq_n_*` 原来逐道 `mov v.b[k], w` 十六条
struct InsertChainSplat;

impl<'a> Rule<'a> for InsertChainSplat {
    type Root = llvm::InsertElementOp;

    fn rewrite(&self, r: &llvm::InsertElementOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let res = ssa.op(op).results()[0];
        // 链尾：结果不再被另一环当向量用
        if ssa.value(res).uses().iter().any(|u| ssa.op(u.op).get::<llvm::InsertElementOp>().is_some_and(|i| i.vector == res)) {
            return false;
        }
        let Some(n) = crate::layout::fixed_vector(ctx, r.res).map(|(n, _)| n as usize) else { return false };
        if n < 2 {
            return false;
        }
        let mut seen = alloc::vec![false; n];
        let mut cur = r.clone();
        loop {
            let Some(k) = ssa.const_u64(cur.position).map(|k| k as usize).filter(|&k| k < n) else { return false };
            seen[k] = true;
            let Some(prev) = ssa.value(cur.vector).defining::<llvm::InsertElementOp>() else { break };
            if prev.value != r.value || ssa.value(cur.vector).uses().len() != 1 {
                break;
            }
            cur = prev;
        }
        if !seen.iter().all(|&b| b) {
            return false;
        }
        let Some(pw) = ctx.scalar_int_width(ssa.value(r.position).ty()) else { return false };
        let base = cur.vector;
        let z = rw.llvm_const_bits(ctx, pw, 0, At::Before(op));
        let ins = rw.create_value(&llvm::InsertElementOp { vector: base, value: r.value, position: z, res: r.res, ..Default::default() }, op);
        let mask = AttrData::DenseArray { elem: Ty::I32, values: alloc::vec![0i64; n].into_boxed_slice() };
        rw.replace_with(op, &llvm::ShuffleVectorOp { v1: ins, v2: ins, mask: ctx.attr(mask), res: r.res, ..Default::default() })
    }
}

/// llvm.or
struct Or;

impl<'a> Rule<'a> for Or {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // 相邻两字节拼成 u16（小端，同 LLVM 的读合并）：zext(load p) | zext(load p+1) << 8 → zext(load i16 p)。
        // deflate find_match 的 read_u16_le：两条 ldrb + orr 成一条 ldurh
        if let Some(w) = ctx.scalar_int_width(r.res).filter(|&w| (16..=64).contains(&w))
            && let Some(addr) = adjacent_bytes(rw.ssa(), op, r.lhs, r.rhs)
        {
            let t16 = Ty::I16;
            let align = Some(ctx.attr(AttrData::int(1, Some(Ty::I64))));
            let h_res = t16;
            let ld = rw.create_value(&llvm::LoadOp { addr, alignment: align, res: h_res, ..Default::default() }, op);
            if w == 16 {
                return to_value(rw, op, ld);
            }
            return rw.replace_with(op, &llvm::ZExtOp { arg: ld, res: r.res, ..Default::default() });
        }
        if let Some(w) = ctx.scalar_int_width(r.res)
            && let Some(b) = byte_splat(rw.ssa(), op, w)
        {
            // 同一个字节铺满每个字节位置（[b; 8] 读成 u64，hashbrown 的 h2 组匹配）：一次乘法
            let k = rw.llvm_const_bits(ctx, w, ApInt::low_bits(0x0101_0101_0101_0101, w), At::Before(op));
            return rw.replace_with(op, &llvm::MulOp { lhs: b, rhs: k, res: r.res, ..Default::default() });
        }
        // 提公因式：or(and(a, n), and(b, n)) → and(or(a, b), n)（两个 and 只此一处用；n 是同一个值、或同一个 x 的两个 ~x）
        if let Some(w) = ctx.scalar_int_width(r.res).filter(|&w| w <= 64) {
            let ssa = rw.ssa();
            let and = |v: ValueId| ssa.value(v).defining::<llvm::AndOp>().filter(|_| ssa.value(v).uses().len() == 1);
            let same = |p: ValueId, q: ValueId| p == q || not_of(ssa, p, w).is_some_and(|x| not_of(ssa, q, w) == Some(x));
            if let (Some(a), Some(b)) = (and(r.lhs), and(r.rhs)) {
                for (an, ao) in [(a.rhs, a.lhs), (a.lhs, a.rhs)] {
                    for (bn, bo) in [(b.rhs, b.lhs), (b.lhs, b.rhs)] {
                        if same(an, bn) && ssa.const_u64(an).is_none() {
                            let h_res = r.res;
                            let t = rw.create_value(&llvm::OrOp { lhs: ao, rhs: bo, res: h_res, ..Default::default() }, op);
                            return rw.replace_with(op, &llvm::AndOp { lhs: t, rhs: an, res: r.res, ..Default::default() });
                        }
                    }
                }
            }
        }
        if let Some(c) = nan_pair(rw.ssa(), r.lhs, r.rhs, true) {
            return rw.replace_with(op, &c);
        }
        if let Some(v) = implied_pair(rw.ssa(), r.lhs, r.rhs, ICmpPredicate::Ne) {
            return to_value(rw, op, v);
        }
        if let Some(v) = bound_pair(rw.ssa(), r.lhs, r.rhs, false) {
            return to_value(rw, op, v);
        }
        if let Some((x, k, w)) = sign_range_pair(rw.ssa(), r.lhs, r.rhs, false)
        {
            let rhs = rw.llvm_const_bits(ctx, w, k, At::Before(op));
            return rw.replace_with(op, &llvm::ICmpOp { lhs: x, rhs, predicate: ICmpPredicate::Slt, res: mlircontext::Ty::I1, ..Default::default() });
        }
        let res = r.res.clone();
        binary(rw, op, Bin::Or, r.lhs, r.rhs, res)
    }
}

/// 两个判 NaN 合成一次比较（同 LLVM foldLogicOfFCmps）：`x 是 NaN || y 是 NaN` → `fcmp uno x, y`（`nan`），
/// `x 不是 && y 不是` → `fcmp ord x, y`
fn nan_pair(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId, nan: bool) -> Option<llvm::FCmpOp> {
    let ((x, nx), (y, ny)) = (nan_test(ssa, a)?, nan_test(ssa, b)?);
    let predicate = if nan { llvm::FCmpPredicate::Uno } else { llvm::FCmpPredicate::Ord };
    (nx == nan && ny == nan && ssa.value(x).ty() == ssa.value(y).ty()).then(|| llvm::FCmpOp { lhs: x, rhs: y, predicate, res: ssa.value(a).ty(), ..Default::default() })
}

/// 同一个 x 与两个不同常量的比较（同 LLVM InstCombine foldAndOrOfICmps 的区间合并）：`(x != a) | (x == b)`、`(x == a) & (x != b)`（a ≠ b）
/// 后一个蕴含 / 被蕴含于前一个，整体就是前一个（`outer` 为 Ne 时是 or、Eq 时是 and）。hex 的 Option<char>::None 判断：
/// `c != 0x110000 || c == 0`
fn implied_pair(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId, outer: ICmpPredicate) -> Option<ValueId> {
    let inner = if outer == ICmpPredicate::Ne { ICmpPredicate::Eq } else { ICmpPredicate::Ne };
    let cmp = |v: ValueId| {
        let c = ssa.value(v).defining::<llvm::ICmpOp>()?;
        let k = ssa.const_u64(c.rhs)?;
        Some((c.predicate, c.lhs, k))
    };
    let (ca, cb) = (cmp(a)?, cmp(b)?);
    for ((x, y), keep) in [((ca, cb), a), ((cb, ca), b)] {
        if x.0 == outer && y.0 == inner && x.1 == y.1 && x.2 != y.2 {
            return Some(keep);
        }
    }
    None
}

/// 同一个 x 的两个无符号上界（`x <u a` / `x <=u a`）或两个无符号下界（`x >u a` / `x >=u a`）比较的与 / 或：
/// 与取更紧的那个、或取更松的那个（另一个被它蕴含 / 蕴含它），整体就是那一个比较。fastrand 的
/// `u32(1..1000)` 拒绝采样：`lo <u 999 && lo <u 562` → `lo <u 562`（同 LLVM InstCombine 的 icmp 范围合并）
fn bound_pair(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId, and: bool) -> Option<ValueId> {
    use ICmpPredicate as P;
    // （x，上界时为 true，排他的界：`x <u k`；`x <=u k` 记成 `x <u k + 1`。下界：`x >u k`；`x >=u k` 记成 `x >u k - 1`）
    let bound = |v: ValueId| -> Option<(ValueId, bool, i128)> {
        let c = ssa.value(v).defining::<llvm::ICmpOp>()?;
        let k = i128::from(ssa.const_u64(c.rhs)?);
        match c.predicate {
            P::Ult => Some((c.lhs, true, k)),
            P::Ule => Some((c.lhs, true, k + 1)),
            P::Ugt => Some((c.lhs, false, k)),
            P::Uge => Some((c.lhs, false, k - 1)),
            _ => None,
        }
    };
    let ((xa, ua, ka), (xb, ub, kb)) = (bound(a)?, bound(b)?);
    // 常量按无符号比较：负的（高位为 1 的）不做，免得符号 / 位宽的换算出错
    if xa != xb || ua != ub || ka < 0 || kb < 0 {
        return None;
    }
    // 上界：与取小的、或取大的；下界反过来
    let keep_a = if ua == and { ka <= kb } else { ka >= kb };
    Some(if keep_a { a } else { b })
}

/// 同一个 x 的无符号界与符号判断，0 < K < 2^(w−1)：或 `x <u K || x 为负` → `x <s K`，
/// 与（`and`）`x >=u K && x 非负` → `x >=s K`；返回 (x, K, 位宽)。libm 的 log / log10 / log1p 入口判特殊值：
/// `hx < 0x00100000 || (hx >> 31) != 0`（同 LLVM InstCombine 的 icmp 范围合并）
fn sign_range_pair(ssa: &StaticSingleAssignment<'_>, a: ValueId, b: ValueId, and: bool) -> Option<(ValueId, u64, u32)> {
    let ctx = ssa.ctx();
    use ICmpPredicate as P;
    let cmp = |v: ValueId| {
        let c = ssa.value(v).defining::<llvm::ICmpOp>()?;
        let k = ssa.const_u64(c.rhs)?;
        Some((c.predicate, c.lhs, k))
    };
    let bound = |v: ValueId| {
        let (p, x, k) = cmp(v)?;
        match (p, and) {
            (P::Ult, false) | (P::Uge, true) => Some((x, k)),
            (P::Ule, false) | (P::Ugt, true) => Some((x, k.checked_add(1)?)),
            _ => None,
        }
    };
    // 或要"x 为负"，与要"x 非负"
    let sign = |v: ValueId| {
        let (p, x, k) = cmp(v)?;
        match (p, and, k) {
            (P::Slt, false, 0) | (P::Sge, true, 0) => Some(x),
            (P::Ne | P::Ugt, false, 0) | (P::Eq, true, 0) => sign_bit_of(ssa, x),
            _ => None,
        }
    };
    [(a, b), (b, a)].into_iter().find_map(|(p, q)| {
        let ((x, k), y) = (bound(p)?, sign(q)?);
        let w = ctx.scalar_int_width(ssa.value(x).ty()).filter(|w| (2..=64).contains(w))?;
        (x == y && k > 0 && k < 1u64 << (w - 1)).then_some((x, k, w))
    })
}

/// llvm.xor：另有 `xor (icmp ..), true` → 取反谓词
struct Xor;

impl<'a> Rule<'a> for Xor {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) == Some(1) && rw.ssa().const_u64(r.rhs) == Some(1) {
            let ssa = rw.ssa();
            if let Some(def) = ssa.value(r.lhs).defining_op()
                && let Some(c) = ssa.op(def).get::<llvm::ICmpOp>()
                && ssa.value(r.lhs).uses().len() == 1
            {
                let flipped = llvm::ICmpOp { predicate: c.predicate.inverse(), ..c };
                return rw.replace_with(op, &flipped);
            }
            // 德摩根（同 LLVM InstCombine::visitXor 对可免费取反的 and / or）：`xor (and x, y), true` → `or !x, !y`、
            // `xor (or x, y), true` → `and !x, !y`，x、y 都是只用这一次的比较（取反只是换谓词）。deflate compress_inner 的
            // `a && !(b && c)` 因此成为纯粹的与 / 或比较树，能进 ccmp 链（原来 xor 挡在中间，物化成 csinc / and / eor）
            if let Some(def) = ssa.value(r.lhs).defining_op()
                && ssa.value(r.lhs).uses().len() == 1
                && let Some((and, x, y)) = ssa
                    .op(def)
                    .get::<llvm::AndOp>()
                    .map(|o| (true, o.lhs, o.rhs))
                    .or_else(|| ssa.op(def).get::<llvm::OrOp>().map(|o| (false, o.lhs, o.rhs)))
            {
                let cmp = |v: ValueId| ssa.value(v).defining::<llvm::ICmpOp>().filter(|_| ssa.value(v).uses().len() == 1);
                if x != y
                    && let (Some(cx), Some(cy)) = (cmp(x), cmp(y))
                {
                    let nx = rw.create_value(&llvm::ICmpOp { predicate: cx.predicate.inverse(), ..cx }, op);
                    let ny = rw.create_value(&llvm::ICmpOp { predicate: cy.predicate.inverse(), ..cy }, op);
                    return if and {
                        rw.replace_with(op, &llvm::OrOp { lhs: nx, rhs: ny, res: r.res, ..Default::default() })
                    } else {
                        rw.replace_with(op, &llvm::AndOp { lhs: nx, rhs: ny, res: r.res, ..Default::default() })
                    };
                }
            }
        }
        if let Some(v) = xor_factor(rw, op, r)
        {
            return to_value(rw, op, v);
        }
        let res = r.res.clone();
        binary(rw, op, Bin::Xor, r.lhs, r.rhs, res)
    }
}

/// 三路比较的结果再和常量比：`v = zext(x > y) - zext(x < y)`（rustc 后端的 `Ord::cmp`，
/// 有符号或无符号，外面可再套一层 sext），`icmp P v, C` 只看 v ∈ {-1, 0, 1} 里哪些满足：{-1} → `x < y`、{0} → `x == y`、
/// {1} → `x > y`、{-1, 0} → `x <= y`、{0, 1} → `x >= y`、{-1, 1} → `x != y`，全满足 / 都不满足为常量（同 LLVM InstCombine
/// 对 scmp / ucmp 的折叠）。serde_json BTreeMap insert 的键比较：memcmp 之后先物化 Ordering 再 `cmn #1; b.eq`
fn three_way_cmp(rw: &mut Rewriter<'_, '_>, op: OpId, r: &llvm::ICmpOp) -> Option<bool> {
    let ctx = rw.ctx();
    use llvm::ICmpPredicate as P;
    let ssa = rw.ssa();
    let c = ssa.const_u64(r.rhs)?;
    let wv = ctx.scalar_int_width(ssa.value(r.lhs).ty())?;
    let c = signed(c, wv);
    let mut v = r.lhs;
    if let Some(e) = ssa.value(v).defining::<llvm::SExtOp>() {
        v = e.arg;
    }
    let sub = ssa.value(v).defining::<llvm::SubOp>()?;
    let zarg = |x: ValueId| ssa.value(x).defining::<llvm::ZExtOp>().and_then(|z| ssa.value(z.arg).defining::<llvm::ICmpOp>());
    let (g, l) = (zarg(sub.lhs)?, zarg(sub.rhs)?);
    let signed_cmp = match (g.predicate, l.predicate) {
        (P::Sgt, P::Slt) => true,
        (P::Ugt, P::Ult) => false,
        _ => return None,
    };
    if (g.lhs, g.rhs) != (l.lhs, l.rhs) {
        return None;
    }
    let (x, y) = (g.lhs, g.rhs);
    // v 的三个可能值里哪些满足 `P v, C`（v 按 wv 位有符号 / 无符号解释）
    let holds = |k: i64| -> Option<bool> {
        let (ks, cs) = (k, c);
        let (ku, cu) = (ApInt::low_bits(k as u64, wv), ApInt::low_bits(c as u64, wv));
        Some(match r.predicate {
            P::Eq => ks == cs,
            P::Ne => ks != cs,
            P::Sgt => ks > cs,
            P::Sge => ks >= cs,
            P::Slt => ks < cs,
            P::Sle => ks <= cs,
            P::Ugt => ku > cu,
            P::Uge => ku >= cu,
            P::Ult => ku < cu,
            P::Ule => ku <= cu,
        })
    };
    let set = (holds(-1)?, holds(0)?, holds(1)?);
    let pick = |s: P, u: P| if signed_cmp { s } else { u };
    let pred = match set {
        (false, false, false) | (true, true, true) => {
            let k = rw.llvm_const_bits(ctx, 1, u64::from(set.0), At::Before(op));
            return Some(to_value(rw, op, k));
        }
        (true, false, false) => pick(P::Slt, P::Ult),
        (false, true, false) => P::Eq,
        (false, false, true) => pick(P::Sgt, P::Ugt),
        (true, true, false) => pick(P::Sle, P::Ule),
        (false, true, true) => pick(P::Sge, P::Uge),
        (true, false, true) => P::Ne,
    };
    Some(rw.replace_with(op, &llvm::ICmpOp { lhs: x, rhs: y, predicate: pred, res: r.res, ..Default::default() }))
}

/// xor 提公因式（and 对 xor 可分配，同 LLVM InstCombine 的 tryFactorization）：
/// `(x & y) ^ (x & z)` → `x & (y ^ z)`；隔一层 xor 也做：`(p ^ (x & y)) ^ (x & z)` → `p ^ (x & (y ^ z))`。
/// 被吃掉的 and、里层 xor 都只此一处用。SHA-1 的多数函数 Maj = (b&c) ^ (b&d) ^ (c&d)：5 条 → 4 条
fn xor_factor(rw: &mut Rewriter<'_, '_>, op: OpId, r: &llvm::XOrOp) -> Option<ValueId> {
    let ssa = rw.ssa();
    let single = |v: ValueId| ssa.value(v).uses().len() == 1;
    let and = |v: ValueId| ssa.value(v).defining::<llvm::AndOp>().filter(|_| single(v)).map(|a| (a.lhs, a.rhs));
    // 两个 and 的公因子与各自剩下的那边
    let common = |a: (ValueId, ValueId), b: (ValueId, ValueId)| -> Option<(ValueId, ValueId, ValueId)> {
        for (x, y) in [(a.0, a.1), (a.1, a.0)] {
            for (x2, z) in [(b.0, b.1), (b.1, b.0)] {
                if x == x2 {
                    return Some((x, y, z));
                }
            }
        }
        None
    };
    let res = r.res.clone();
    // 直接：两边都是 and
    if let (Some(a), Some(b)) = (and(r.lhs), and(r.rhs))
        && let Some((x, y, z)) = common(a, b)
    {
        let t = rw.create_value(&llvm::XOrOp { lhs: y, rhs: z, res, ..Default::default() }, op);
        return Some(rw.create_value(&llvm::AndOp { lhs: x, rhs: t, res, ..Default::default() }, op));
    }
    // 隔一层：一边是 and，另一边是只此一处用的 xor，它的一边是 and
    for (inner, outer) in [(r.lhs, r.rhs), (r.rhs, r.lhs)] {
        let Some(b) = and(outer) else { continue };
        let Some(ix) = ssa.value(inner).defining::<llvm::XOrOp>().filter(|_| single(inner)) else { continue };
        for (p, q) in [(ix.lhs, ix.rhs), (ix.rhs, ix.lhs)] {
            let Some(a) = and(q) else { continue };
            let Some((x, y, z)) = common(a, b) else { continue };
            let t = rw.create_value(&llvm::XOrOp { lhs: y, rhs: z, res, ..Default::default() }, op);
            let m = rw.create_value(&llvm::AndOp { lhs: x, rhs: t, res, ..Default::default() }, op);
            return Some(rw.create_value(&llvm::XOrOp { lhs: p, rhs: m, res, ..Default::default() }, op));
        }
    }
    None
}

/// llvm.shl
struct Shl;

impl<'a> Rule<'a> for Shl {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::Shl, r.lhs, r.rhs, res)
    }
}

/// llvm.lshr
struct LShr;

impl<'a> Rule<'a> for LShr {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // `(X << c1) >> c2`（逻辑右移，同 LLVM InstCombine），c1 <= c2，左移带 `nuw` 或 X 是不宽于 `位宽 - c1` 位的整数零扩展来的
        // （左移不丢位）：`X >> (c2 - c1)`，c1 = c2 时就是 X。fastrand `u8(..8)` 的旋转量 `((x as u32 as u64) << 3) >> 32`
        // → `x >> 29`（原来 ubfx; lsl; neg lsr 三条）
        if let Some(s) = rw.ssa().value(r.lhs).defining::<llvm::ShlOp>()
            && let (Some(c1), Some(c2)) = (rw.ssa().const_u64(s.rhs), rw.ssa().const_u64(r.rhs))
            && c1 <= c2
            && let Some((w, _)) = Shaped::int_width_of(r.res, ctx)
            && u64::from(w) > c2
            && (s.overflow_flags.contains(IntegerOverflowFlags::nuw)
                || rw.ssa().value(s.lhs).defining::<llvm::ZExtOp>().is_some_and(|z| Shaped::int_width_of(rw.ssa().value(z.arg).ty(), ctx).is_some_and(|(n, _)| u64::from(n) + c1 <= u64::from(w))))
        {
            let x = s.lhs;
            if c1 == c2 {
                return to_value(rw, op, x);
            }
            let k = rw.llvm_const_bits(ctx, w, c2 - c1, At::Before(op));
            return rw.replace_with(op, &llvm::LShrOp { lhs: x, rhs: k, res: r.res, ..Default::default() });
        }
        let res = r.res.clone();
        binary(rw, op, Bin::LShr, r.lhs, r.rhs, res)
    }
}

/// llvm.ashr
struct AShr;

impl<'a> Rule<'a> for AShr {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::AShr, r.lhs, r.rhs, res)
    }
}

/// llvm.udiv
struct UDiv;

impl<'a> Rule<'a> for UDiv {
    type Root = llvm::UDivOp;

    fn rewrite(&self, r: &llvm::UDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::UDiv, r.lhs, r.rhs, res)
    }
}

/// llvm.sdiv
struct SDiv;

impl<'a> Rule<'a> for SDiv {
    type Root = llvm::SDivOp;

    fn rewrite(&self, r: &llvm::SDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::SDiv, r.lhs, r.rhs, res)
    }
}

/// llvm.urem
struct URem;

impl<'a> Rule<'a> for URem {
    type Root = llvm::URemOp;

    fn rewrite(&self, r: &llvm::URemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::URem, r.lhs, r.rhs, res)
    }
}

/// llvm.srem
struct SRem;

impl<'a> Rule<'a> for SRem {
    type Root = llvm::SRemOp;

    fn rewrite(&self, r: &llvm::SRemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        binary(rw, op, Bin::SRem, r.lhs, r.rhs, res)
    }
}

/// llvm.icmp 的化简：原来一个 238 行的 if 链，按变换拆成独立规则（Root = ICmpOp）。次序写在 BENEFIT 上（17 → 2，
/// 原 if 链的代码次序；其余 ICmp 规则 GepNull / ThreeWay / MinMaxCmp 是默认的 1，排在后面）；
/// 驱动按 BENEFIT 降序试、第一条成功生效，与原 if 链"按顺序第一个成立的分支生效"相同。
/// 开关（cmp3 / edgerange / signbit）不在规则里查，按开关决定登记不登记（见 register）

/// 三路比较
struct ICmpThreeWay;

impl<'a> Rule<'a> for ICmpThreeWay {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 17;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        if let Some(done) = three_way_cmp(rw, op, r)
        {
            return done;
        }
        false
    }
}

/// 块参数与常量按入边条件折常量
struct ICmpEdgeRange;

impl<'a> Rule<'a> for ICmpEdgeRange {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 16;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        // 块参数与常量的无符号比较：每条入边上送进来的值都被那条边的分支条件限定在同一边时折成常量（同 LLVM 的
        // LazyValueInfo / CorrelatedValuePropagation 按边合并 phi 的范围）。xxh64 的 `while input.len() >= 32`：rustc 出的就是
        // 转好的循环，头里 `remaining <u 32` 的越界检查没有支配它的条件，但进来的那条边有 `len >=u 32`、回边有
        // `!(rem − 32 <u 32)`，每圈多一次比较与跳转。
        if let Some(c) = rw.ssa().const_u64(r.rhs)
            && let Some(w) = ctx.scalar_int_width(rw.ssa().value(r.lhs).ty())
            && let Some(v) = edge_range_fold(rw.ssa(), r.predicate, r.lhs, c, w)
        {
            return to_const(rw, op, 1, u64::from(v));
        }
        false
    }
}

/// 符号位判断
struct ICmpSignBit;

impl<'a> Rule<'a> for ICmpSignBit {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 15;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        // 符号位判断：`(x >>u (W−1)) != 0` → `x <s 0`，`== 0` → `x >=s 0`（同 LLVM；选指令出 tbnz / tbz）。
        // ryu format32 / format64 入口取符号位既给分支又当长度。
        if matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne)
            && rw.ssa().const_u64(r.rhs) == Some(0)
            && let Some(x) = sign_bit_of(rw.ssa(), r.lhs)
        {
            let ty = rw.ssa().value(x).ty();
            let w = ctx.scalar_int_width(ty).unwrap_or(64);
            let z = rw.llvm_const_bits(ctx, w, 0, At::Before(op));
            let predicate = if r.predicate == ICmpPredicate::Ne { ICmpPredicate::Slt } else { ICmpPredicate::Sge };
            return rw.update(op, &llvm::ICmpOp { lhs: x, rhs: z, predicate, ..r.clone() });
        }
        false
    }
}

/// 同一基址、常量偏移的两个指针判等
struct ICmpPtrSameBase;

impl<'a> Rule<'a> for ICmpPtrSameBase {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 14;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        // 同一基址、常量偏移的两个指针判等
        if matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne) && ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).is_none() {
            let (ba, oa) = crate::analysis::decompose(rw.ssa(), r.lhs);
            let (bb, ob) = crate::analysis::decompose(rw.ssa(), r.rhs);
            if ba == bb && (ba != r.lhs || bb != r.rhs) {
                return to_const(rw, op, 1, u64::from((oa == ob) == (r.predicate == ICmpPredicate::Eq)));
            }
        }
        false
    }
}

/// p == gep inbounds p[n] → n == 0
struct ICmpGepZero;

impl<'a> Rule<'a> for ICmpGepZero {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 13;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        // p == gep inbounds p[n]（元素一个字节）→ n == 0（同 LLVM：inbounds 的偏移不回绕）
        if matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne) {
            let ssa = rw.ssa();
            for (p, q) in [(r.lhs, r.rhs), (r.rhs, r.lhs)] {
                let Some(g) = ssa.value(q).defining::<llvm::GEPOp>() else { continue };
                let byte = matches!(ctx.attr_data(g.elem_type), AttrData::Type(t) if ctx.scalar_int_width(*t) == Some(8) || (LlvmArray::of(*t, ctx).map(|a| a.len) == Some(1) && LlvmArray::of(*t, ctx).map(|a| a.elem) == Some(Ty::I8)));
                let inb = g.no_wrap_flags.and_then(|a| ctx.attr_data(a).as_i64()).is_some_and(|b| b & 1 != 0);
                if g.base == p && byte && inb && g.dynamic_indices.len() == 1 {
                    let n = g.dynamic_indices[0];
                    let Some(nw) = ctx.scalar_int_width(ssa.value(n).ty()) else { continue };
                    let z = rw.llvm_const_bits(ctx, nw, 0, At::Before(op));
                    return rw.replace_with(op, &llvm::ICmpOp { lhs: n, rhs: z, ..r.clone() });
                }
            }
        }
        false
    }
}

/// 两边都是常量
struct ICmpConstFold;

impl<'a> Rule<'a> for ICmpConstFold {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 12;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        let Some(w) = ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()) else { return false };
        let (ca, cb) = (rw.ssa().const_u64(r.lhs), rw.ssa().const_u64(r.rhs));
        if let (Some(a), Some(b)) = (ca, cb) {
            return to_const(rw, op, 1, u64::from(r.predicate.holds(a, b, w)));
        }
        false
    }
}

/// 两边是同一个值
struct ICmpSameOperand;

impl<'a> Rule<'a> for ICmpSameOperand {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 11;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        if ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).is_none() {
            return false;
        }
        if r.lhs == r.rhs {
            let t = matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Sle | ICmpPredicate::Sge | ICmpPredicate::Ule | ICmpPredicate::Uge);
            return to_const(rw, op, 1, u64::from(t));
        }
        false
    }
}

/// x 的低 k 位已知为 0
struct ICmpKnownLowZeros;

impl<'a> Rule<'a> for ICmpKnownLowZeros {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 10;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        let Some(w) = ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()) else { return false };
        let cb = rw.ssa().const_u64(r.rhs);
        // x 的低 k 位已知为 0：x ≥u 2^k ⇔ x ≠ 0，x <u 2^k ⇔ x == 0（同 LLVM 按已知位化简）。slice::chunks_exact(8) 的计数：
        // 剩余长度从 8 的倍数起每圈减 8，`rem >= 8` 成了 `rem != 0`，之后 sub + 与 0 比合成 subs
        if let Some(c) = cb.filter(|&c| c > 1) {
            let p2 = |k: u64| k.is_power_of_two().then(|| k.trailing_zeros());
            let pred = match r.predicate {
                ICmpPredicate::Uge => p2(c).map(|k| (k, ICmpPredicate::Ne)),
                ICmpPredicate::Ult => p2(c).map(|k| (k, ICmpPredicate::Eq)),
                ICmpPredicate::Ugt => c.checked_add(1).and_then(p2).map(|k| (k, ICmpPredicate::Ne)),
                ICmpPredicate::Ule => c.checked_add(1).and_then(p2).map(|k| (k, ICmpPredicate::Eq)),
                _ => None,
            };
            if let Some((k, np)) = pred
                && low_zeros(rw.ssa(), r.lhs, w, &mut Vec::new(), LOW_ZERO_DEPTH) >= k
            {
                let z = rw.llvm_const_bits(ctx, w, 0, At::Before(op));
                return rw.replace_with(op, &llvm::ICmpOp { rhs: z, predicate: np, ..r.clone() });
            }
        }
        false
    }
}

/// `icmp eq / ne (and x, 2^k), 2^k` → `icmp ne / eq (and x, 2^k), 0`
/// （同 LLVM InstCombine 的规范形）。与 0 比的才认得成单个位测试：deflate compress_block 热环里 `and w, #1; cmp x, #1; b.eq`，
/// LLVM 一条 `tbnz w, #0`
struct ICmpBitEqMask;

impl<'a> Rule<'a> for ICmpBitEqMask {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 10;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let np = match r.predicate {
            ICmpPredicate::Eq => ICmpPredicate::Ne,
            ICmpPredicate::Ne => ICmpPredicate::Eq,
            _ => return false,
        };
        let Some(w) = ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).filter(|&w| w <= 64) else { return false };
        let Some(c) = rw.ssa().const_u64(r.rhs).filter(|c| c.is_power_of_two()) else { return false };
        let Some(a) = rw.ssa().value(r.lhs).defining::<llvm::AndOp>() else { return false };
        let low = |k: u64| if w < 64 { k & ((1u64 << w) - 1) } else { k };
        let mask = [a.rhs, a.lhs].into_iter().find_map(|m| rw.ssa().const_u64(m));
        if mask.map(low) != Some(low(c)) {
            return false;
        }
        let z = rw.llvm_const_bits(ctx, w, 0, At::Before(op));
        rw.replace_with(op, &llvm::ICmpOp { rhs: z, predicate: np, ..r.clone() })
    }
}

/// usub.sat(a, C) 与 0 比
struct ICmpUSubSatZero;

impl<'a> Rule<'a> for ICmpUSubSatZero {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 9;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        if ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).is_none() {
            return false;
        }
        let cb = rw.ssa().const_u64(r.rhs);
        // usub.sat(a, C) 与 0 比（ne / ugt 0 → a >u C；eq / ule 0 → a ≤u C，同 LLVM）：base64 的 `while i <= len.saturating_sub(26)` 的入口
        // 守卫直接给出 len > 26，constraint-elim 才证得出循环里 i + 26 ≤ len
        if cb == Some(0)
            && let Some(u) = rw.ssa().value(r.lhs).defining::<llvm::USubSat>()
            && rw.ssa().const_u64(u.b).is_some()
        {
            let p = match r.predicate {
                ICmpPredicate::Ne | ICmpPredicate::Ugt => Some(ICmpPredicate::Ugt),
                ICmpPredicate::Eq | ICmpPredicate::Ule => Some(ICmpPredicate::Ule),
                _ => None,
            };
            if let Some(p) = p {
                return rw.replace_with(op, &llvm::ICmpOp { lhs: u.a, rhs: u.b, predicate: p, ..r.clone() });
            }
        }
        false
    }
}

/// select(a <u C, a, K) == 0、块参数处处不为 0 的 == 0
struct ICmpSelectZero;

impl<'a> Rule<'a> for ICmpSelectZero {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 8;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        let Some(w) = ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()) else { return false };
        let cb = rw.ssa().const_u64(r.rhs);
        if matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne) && cb == Some(0) {
            let ssa = rw.ssa();
            // select(a <u C 或 a ≤u C, a, K) == 0，K ≠ 0：a == 0 时条件一定成立，就是 a == 0（slice::chunks 的 min(len, 16)）
            if let Some(sel) = ssa.value(r.lhs).defining::<llvm::SelectOp>()
                && ssa.const_u64(sel.false_value).is_some_and(|k| ApInt::low_bits(k, w) != 0)
                && let Some(c) = ssa.value(sel.condition).defining::<llvm::ICmpOp>()
                && c.lhs == sel.true_value
                && (c.predicate == ICmpPredicate::Ule || (c.predicate == ICmpPredicate::Ult && ssa.const_u64(c.rhs).is_some_and(|k| k != 0)))
            {
                return rw.replace_with(op, &llvm::ICmpOp { lhs: sel.true_value, ..r.clone() });
            }
            // 块参数在每条进来的边上都不为 0（常量、自己传回自己、或这条边的条件说它不为 0）：== 0 为假
            if nonzero_arg(ssa, r.lhs) {
                return to_const(rw, op, 1, u64::from(r.predicate == ICmpPredicate::Ne));
            }
        }
        false
    }
}

/// 常量挪到右边
struct ICmpConstToRhs;

impl<'a> Rule<'a> for ICmpConstToRhs {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 7;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        if ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).is_none() {
            return false;
        }
        let (ca, _cb) = (rw.ssa().const_u64(r.lhs), rw.ssa().const_u64(r.rhs));
        if ca.is_some() {
            let new = llvm::ICmpOp { lhs: r.rhs, rhs: r.lhs, predicate: r.predicate.swapped(), ..r.clone() };
            return rw.update(op, &new);
        }
        false
    }
}

/// icmp eq / ne (select c, A, B), C：比较分到两臂（见 [`select_arms`]）
struct ICmpSelectSplit;

impl<'a> Rule<'a> for ICmpSelectSplit {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 6;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        let Some(w) = ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()) else { return false };
        let Some((sel, ka, kb)) = select_arms(rw, r, w) else { return false };
        let one = |rw: &mut Rewriter<'_, 'a>, b: bool| rw.llvm_const_bits(ctx, 1, u64::from(b), At::Before(op));
        match (ka, kb) {
            (Some(a), Some(b)) => {
                let (t, f) = (one(rw, a), one(rw, b));
                return rw.replace_with(op, &llvm::SelectOp { condition: sel.condition, true_value: t, false_value: f, res: mlircontext::Ty::I1, ..Default::default() });
            }
            // 只有一臂已知：c && / || 另一臂的比较（c 取反时取反谓词）。c 要是 icmp：与 / 或的两边都是只用一次的新 icmp，
            // 选指令出 cmp + ccmp（5b c7f7f939c），i1 不物化（没有 ccmp 时 hex 反而变长）
            (Some(a), None) | (None, Some(a)) => {
                let true_known = ka.is_some();
                let Some(c) = rw.ssa().value(sel.condition).defining::<llvm::ICmpOp>() else { return false };
                // 真臂已知：结果 = c ? a : (B op C)；a 为真 → c || cmp_B，a 为假 → !c && cmp_B
                // 假臂已知：结果 = c ? (A op C) : a；a 为真 → !c || cmp_A，a 为假 → c && cmp_A
                let other = if true_known { sel.false_value } else { sel.true_value };
                let negate = true_known != a;
                let pred = if negate { c.predicate.inverse() } else { c.predicate };
                let h_res = mlircontext::Ty::I1;
                let cc = rw.create_value(&llvm::ICmpOp { lhs: c.lhs, rhs: c.rhs, predicate: pred, res: h_res, ..Default::default() }, op);
                let h_res = mlircontext::Ty::I1;
                let cmp = rw.create_value(&llvm::ICmpOp { lhs: other, rhs: r.rhs, predicate: r.predicate, res: h_res, ..Default::default() }, op);
                if a {
                    return rw.replace_with(op, &llvm::OrOp { lhs: cc, rhs: cmp, res: mlircontext::Ty::I1, ..Default::default() });
                }
                return rw.replace_with(op, &llvm::AndOp { lhs: cc, rhs: cmp, res: mlircontext::Ty::I1, ..Default::default() });
            }
            _ => {}
        }
        false
    }
}

/// (a - b) 与 0
struct ICmpSubZero;

impl<'a> Rule<'a> for ICmpSubZero {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 5;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        if ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).is_none() {
            return false;
        }
        let cb = rw.ssa().const_u64(r.rhs);
        // (a - b) 与 0：ugt / ne → a != b，ule / eq → a == b（减法回绕，差为 0 当且仅当相等；同 LLVM instcombine）。
        // 数组 IntoIter 的 `end - start > 0`（stride_load 外层）由此成计数出口，可以完全展开
        if cb == Some(0)
            && let Some(d) = rw.ssa().value(r.lhs).defining::<llvm::SubOp>()
        {
            let pred = match r.predicate {
                ICmpPredicate::Ugt | ICmpPredicate::Ne => Some(ICmpPredicate::Ne),
                ICmpPredicate::Ule | ICmpPredicate::Eq => Some(ICmpPredicate::Eq),
                _ => None,
            };
            if let Some(predicate) = pred {
                let new = llvm::ICmpOp { lhs: d.rhs, rhs: d.lhs, predicate, ..r.clone() };
                return rw.update(op, &new);
            }
        }
        false
    }
}

/// 栈上槽的地址不是 0
struct ICmpAllocaNonZero;

impl<'a> Rule<'a> for ICmpAllocaNonZero {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 4;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        if ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).is_none() {
            return false;
        }
        let cb = rw.ssa().const_u64(r.rhs);
        // 栈上槽的地址不是 0（同 LLVM isKnownNonZero 对 alloca）：切片判空 `ptrtoint(alloca) <= 0` 折掉，
        // 否则 ptrtoint 让 SROA 把槽当逃逸（matmul4 末尾 m.iter().flatten() 的 m）
        let alloca_addr = rw.ssa().value(r.lhs).defining::<llvm::PtrToIntOp>().is_some_and(|p| rw.ssa().value(p.arg).defining::<llvm::AllocaOp>().is_some());
        if alloca_addr && cb == Some(0) {
            match r.predicate {
                ICmpPredicate::Eq | ICmpPredicate::Ule => return to_const(rw, op, 1, 0),
                ICmpPredicate::Ne | ICmpPredicate::Ugt => return to_const(rw, op, 1, 1),
                _ => {}
            }
        }
        false
    }
}

/// 比较常量的规范化
struct ICmpCanonicalizeConst;

impl<'a> Rule<'a> for ICmpCanonicalizeConst {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        let cb = rw.ssa().const_u64(r.rhs);
        // 比较常量的规范化（同 LLVM InstCombine）：hex BytesToHexChars::next 里 `(x + 1) ≤u 0 && zext(x + 1) == 0` 两个比较都是
        // `x == -1`，选指令出 add + cmp + ccmp 三条（LLVM 一条 cmn）
        if let Some(c) = cb
            && let Some(w) = ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).filter(|&w| w <= 64)
        {
            let ssa = rw.ssa();
            // x ≤u 0 → x == 0；x >u 0 → x != 0
            if c == 0 && matches!(r.predicate, ICmpPredicate::Ule | ICmpPredicate::Ugt) {
                let predicate = if r.predicate == ICmpPredicate::Ule { ICmpPredicate::Eq } else { ICmpPredicate::Ne };
                return rw.update(op, &llvm::ICmpOp { predicate, ..r.clone() });
            }
            // x <u 1 → x == 0；x ≥u 1 → x != 0（`Vec::push` 的 `cap - len < 1` 随后成 `cap == len`，见 [`ICmpSubZero`]）
            if c == 1 && w > 1 && matches!(r.predicate, ICmpPredicate::Ult | ICmpPredicate::Uge) {
                let predicate = if r.predicate == ICmpPredicate::Ult { ICmpPredicate::Eq } else { ICmpPredicate::Ne };
                let rhs = rw.llvm_const_bits(ctx, w, 0, At::Before(op));
                return rw.update(op, &llvm::ICmpOp { rhs, predicate, ..r.clone() });
            }
            if matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne) {
                // zext x == C（C 放得进 x 的宽度）→ x == C（i1 的 C = 0 由下面的规则做）
                if let Some(z) = ssa.value(r.lhs).defining::<llvm::ZExtOp>()
                    && let Some(w0) = ctx.scalar_int_width(ssa.value(z.arg).ty()).filter(|&w0| w0 > 1 && w0 < w)
                    && c == ApInt::low_bits(c, w0)
                {
                    let x = z.arg;
                    let k = rw.llvm_const_bits(ctx, w0, c, At::Before(op));
                    return rw.update(op, &llvm::ICmpOp { lhs: x, rhs: k, ..r.clone() });
                }
                // x + C1 == C2 → x == C2 - C1（x 不是这条 add 自己：不可达块里的自引用）
                if let Some(a) = ssa.value(r.lhs).defining::<llvm::AddOp>()
                    && a.lhs != r.lhs
                    && let Some(c1) = ssa.const_u64(a.rhs)
                {
                    let x = a.lhs;
                    let k = rw.llvm_const_bits(ctx, w, ApInt::low_bits(c.wrapping_sub(c1), w), At::Before(op));
                    return rw.update(op, &llvm::ICmpOp { lhs: x, rhs: k, ..r.clone() });
                }
            }
        }
        false
    }
}

/// 与 0 的 ult / uge 折常量、zext i1 与 0 比
struct ICmpZero;

impl<'a> Rule<'a> for ICmpZero {
    type Root = llvm::ICmpOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if ctx.scalar_int_width(r.res) != Some(1) {
            return false;
        }
        if ctx.scalar_int_width(rw.ssa().value(r.lhs).ty()).is_none() {
            return false;
        }
        let cb = rw.ssa().const_u64(r.rhs);
        match (r.predicate, cb) {
            (ICmpPredicate::Ult, Some(0)) => return to_const(rw, op, 1, 0),
            (ICmpPredicate::Uge, Some(0)) => return to_const(rw, op, 1, 1),
            (ICmpPredicate::Ne | ICmpPredicate::Eq, Some(0)) => {
                // icmp ne (zext i1 b), 0 → b；eq → !b
                if let Some(z) = rw.ssa().value(r.lhs).defining::<llvm::ZExtOp>()
                    && ctx.scalar_int_width(rw.ssa().value(z.arg).ty()) == Some(1)
                {
                    if r.predicate == ICmpPredicate::Ne {
                        return to_value(rw, op, z.arg);
                    }
                    let t = rw.llvm_const_bits(ctx, 1, 1, At::Before(op));
                    return rw.replace_with(op, &llvm::XOrOp { lhs: z.arg, rhs: t, res: mlircontext::Ty::I1, ..Default::default() });
                }
            }
            _ => {}
        }
        false
    }
}

/// icmp eq / ne (select c, A, B), C 的进入条件：eq / ne、右边是常量 C、左边是只用一次的 select；给出 select 与两臂和 C
/// 比较的已知结果（eq 时"相等"、ne 时"不等"；C 有一位这一臂不可能为 1 时一定不等）
fn select_arms(rw: &Rewriter<'_, '_>, r: &llvm::ICmpOp, w: u32) -> Option<(llvm::SelectOp, Option<bool>, Option<bool>)> {
    if !matches!(r.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne) {
        return None;
    }
    let ssa = rw.ssa();
    let k = ssa.const_u64(r.rhs)?;
    let sel = ssa.value(r.lhs).defining::<llvm::SelectOp>()?;
    if ssa.value(r.lhs).uses().len() != 1 {
        return None;
    }
    let eq = r.predicate == ICmpPredicate::Eq;
    let known = |v: ValueId| -> Option<bool> {
        if let Some(a) = ssa.const_u64(v) {
            return Some((ApInt::low_bits(a, w) == ApInt::low_bits(k, w)) == eq);
        }
        (ApInt::low_bits(k, w) & !maybe_one(ssa, v, w, MAYBE_ONE_DEPTH) != 0).then_some(!eq)
    };
    let (ka, kb) = (known(sel.true_value), known(sel.false_value));
    Some((sel, ka, kb))
}


/// llvm.select
struct Select;

impl<'a> Rule<'a> for Select {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if let Some(c) = rw.ssa().const_u64(r.condition)
            && ctx.scalar_int_width(rw.ssa().value(r.condition).ty()) == Some(1)
        {
            return to_value(rw, op, if c == 1 { r.true_value } else { r.false_value });
        }
        if r.true_value == r.false_value {
            return to_value(rw, op, r.true_value);
        }
        // `select(x == K, K, x)`、`select(x != K, x, K)` → `x`（x 可以经
        // `ptrtoint` 比，K 为 0 时那一边可以是 `null`；同 LLVM InstSimplify 的 simplifySelectWithICmpCond）。serde_json
        // collect_seq 每个元素 serialize 之后的 `?`：`select(ptrtoint r == 0, null, r)` 连着两层，原来各出 `cmp; csel`
        if let Some(cmp) = rw.ssa().value(r.condition).defining::<llvm::ICmpOp>()
            && matches!(cmp.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne)
        {
            let ssa = rw.ssa();
            let (k_arm, x_arm) = if cmp.predicate == ICmpPredicate::Eq { (r.true_value, r.false_value) } else { (r.false_value, r.true_value) };
            let is_x = |v: ValueId| v == x_arm || ssa.value(v).defining::<llvm::PtrToIntOp>().is_some_and(|p| p.arg == x_arm);
            let side = if is_x(cmp.lhs) { Some(cmp.rhs) } else if is_x(cmp.rhs) { Some(cmp.lhs) } else { None };
            if let Some(k) = side.and_then(|v| ssa.const_u64(v)) {
                let same = ssa.const_u64(k_arm) == Some(k) || (k == 0 && ssa.value(k_arm).defining::<llvm::ZeroOp>().is_some());
                if same {
                    return to_value(rw, op, x_arm);
                }
            }
        }
        // select(!c, a, b) → select(c, b, a)（!c 是 xor c, true；同 LLVM）：slice 小排序的双向归并按 !is_less 选指针，原来先 eor 1 再与 0 比、
        // csel，现在直接按比较的标志 csel
        if let Some(x) = rw.ssa().value(r.condition).defining::<llvm::XOrOp>()
            && ctx.scalar_int_width(rw.ssa().value(r.condition).ty()) == Some(1)
        {
            let ssa = rw.ssa();
            let c = if ssa.const_u64(x.rhs) == Some(1) {
                Some(x.lhs)
            } else if ssa.const_u64(x.lhs) == Some(1) {
                Some(x.rhs)
            } else {
                None
            };
            if let Some(c) = c {
                let n = llvm::SelectOp { condition: c, true_value: r.false_value, false_value: r.true_value, ..r.clone() };
                return rw.update(op, &n);
            }
        }
        // 条件成立时真值已知：select(icmp eq x, K), x, y → K；select(icmp ule x, 0), x, y → 0
        // （hashbrown 的 BitMask::lowest_set_bit 判非零出的 `x <= 0 ? x : 1`，之后 switch 在两个常量上直接变 cond_br）
        if let Some(cmp) = rw.ssa().value(r.condition).defining::<llvm::ICmpOp>()
            && cmp.lhs == r.true_value
            && let Some(k) = rw.ssa().const_u64(cmp.rhs)
            && (cmp.predicate == ICmpPredicate::Eq || (cmp.predicate == ICmpPredicate::Ule && k == 0))
            && let Some(w) = ctx.scalar_int_width(r.res)
            && rw.ssa().const_u64(r.true_value).is_none()
        {
            let kv = rw.llvm_const_bits(ctx, w, k, At::Before(op));
            let n = llvm::SelectOp { true_value: kv, ..r.clone() };
            return rw.replace_with(op, &n);
        }
        if ctx.scalar_int_width(r.res) == Some(1) && ctx.scalar_int_width(rw.ssa().value(r.condition).ty()) == Some(1) {
            match (rw.ssa().const_u64(r.true_value), rw.ssa().const_u64(r.false_value)) {
                (Some(1), Some(0)) => return to_value(rw, op, r.condition),
                (Some(0), Some(1)) => {
                    let t = rw.llvm_const_bits(ctx, 1, 1, At::Before(op));
                    return rw.replace_with(op, &llvm::XOrOp { lhs: r.condition, rhs: t, res: mlircontext::Ty::I1, ..Default::default() });
                }
                // 逻辑与 / 或（`&&` / `||` 降成的 select）另一边是比较时改成按位与 / 或（同 LLVM：
                // 比较没有副作用、不会出错，先算也一样），区间判断（range_of_and）才认得。regex 的 is_ascii_alphanumeric：
                // `select(x >=u 0x30, x <=u 0x39, false)` 原来出 cmp; cset ls; cmp; csel; and #1 三段
                (None, Some(0)) if rw.ssa().value(r.true_value).defining::<llvm::ICmpOp>().is_some() => {
                    return rw.replace_with(op, &llvm::AndOp { lhs: r.condition, rhs: r.true_value, res: mlircontext::Ty::I1, ..Default::default() });
                }
                (Some(1), None) if rw.ssa().value(r.false_value).defining::<llvm::ICmpOp>().is_some() => {
                    return rw.replace_with(op, &llvm::OrOp { lhs: r.condition, rhs: r.false_value, res: mlircontext::Ty::I1, ..Default::default() });
                }
                _ => {}
            }
        }
        false
    }
}

/// 扩展 / 截断的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cast {
    ZExt,
    SExt,
    Trunc,
}

/// `v` 是扩展 / 截断：（种类，源）
fn cast_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(Cast, ValueId)> {
    let def = ssa.value(v).defining_op()?;
    if let Some(z) = ssa.op(def).get::<llvm::ZExtOp>() {
        return Some((Cast::ZExt, z.arg));
    }
    if let Some(s) = ssa.op(def).get::<llvm::SExtOp>() {
        return Some((Cast::SExt, s.arg));
    }
    ssa.op(def).get::<llvm::TruncOp>().map(|t| (Cast::Trunc, t.arg))
}

/// 标量整数类型的位宽（扩展 / 截断的化简认到 128 位：foldhash 的 u128 乘法取高低半）
fn cast_width(ctx: &Context, t: Ty) -> Option<u32> {
    match ctx.ty_data(t) {
        TypeData::Integer { width, .. } if (1..=128).contains(width) => Some(*width),
        _ => None,
    }
}

/// 从 `x` 按种类 `k` 变到类型 `res`（宽度相同就是 `x`）
fn cast_to(rw: &mut Rewriter<'_, '_>, op: OpId, k: Cast, x: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    let (Some(from), Some(to)) = (cast_width(ctx, rw.ssa().value(x).ty()), cast_width(ctx, res)) else { return false };
    if from == to {
        return to_value(rw, op, x);
    }
    let res = res.clone();
    match k {
        Cast::Trunc if from > to => rw.replace_with(op, &llvm::TruncOp { arg: x, res: res, ..Default::default() }),
        Cast::ZExt if from < to => rw.replace_with(op, &llvm::ZExtOp { arg: x, res: res, ..Default::default() }),
        Cast::SExt if from < to => rw.replace_with(op, &llvm::SExtOp { arg: x, res: res, ..Default::default() }),
        _ => false,
    }
}

/// 扩展 / 截断 `k`（`arg` → `res`）的化简
fn cast(rw: &mut Rewriter<'_, '_>, op: OpId, k: Cast, arg: ValueId, res: Ty) -> bool {
    let ctx = rw.ctx();
    let (Some(from), Some(to)) = (cast_width(ctx, rw.ssa().value(arg).ty()), cast_width(ctx, res)) else { return false };
    // i128 常量截到 ≤ 64 位
    if from == 128 && to <= 64 && k == Cast::Trunc
        && let Some(c) = cint128(rw.ssa(), arg)
    {
        return to_const(rw, op, to, ApInt::low_bits(c as u64, to));
    }
    if from > 64 || to > 64 {
        return cast_wide(rw, op, k, arg, res, to);
    }
    if let Some(c) = rw.ssa().const_u64(arg) {
        let v = match k {
            Cast::ZExt | Cast::Trunc => c,
            Cast::SExt => signed(c, from) as u64,
        };
        return to_const(rw, op, to, ApInt::low_bits(v, to));
    }
    let Some((inner, x)) = cast_of(rw.ssa(), arg) else { return false };
    match (k, inner) {
        (Cast::ZExt, Cast::ZExt) => cast_to(rw, op, Cast::ZExt, x, res),
        (Cast::SExt, Cast::SExt) => cast_to(rw, op, Cast::SExt, x, res),
        // sext (zext x)：零扩展过的最高位是 0，符号扩展同零扩展（同 LLVM）
        (Cast::SExt, Cast::ZExt) => cast_to(rw, op, Cast::ZExt, x, res),
        (Cast::Trunc, Cast::Trunc) => cast_to(rw, op, Cast::Trunc, x, res),
        (Cast::Trunc, Cast::ZExt | Cast::SExt) => {
            let Some(xw) = ctx.scalar_int_width(rw.ssa().value(x).ty()) else { return false };
            if xw > to { cast_to(rw, op, Cast::Trunc, x, res) } else { cast_to(rw, op, inner, x, res) }
        }
        _ => false,
    }
}

/// 涉及 64 位以上的扩展 / 截断：只做 `trunc (zext/sext x)` 与同种合并（常量由 [`binary`] 的 i128 分支折）
fn cast_wide(rw: &mut Rewriter<'_, '_>, op: OpId, k: Cast, arg: ValueId, res: Ty, to: u32) -> bool {
    let ctx = rw.ctx();
    let Some((inner, x)) = cast_of(rw.ssa(), arg) else { return false };
    match (k, inner) {
        (Cast::ZExt, Cast::ZExt) => cast_to(rw, op, Cast::ZExt, x, res),
        (Cast::SExt, Cast::SExt) => cast_to(rw, op, Cast::SExt, x, res),
        (Cast::Trunc, Cast::Trunc) => cast_to(rw, op, Cast::Trunc, x, res),
        (Cast::Trunc, Cast::ZExt | Cast::SExt) => {
            let Some(xw) = cast_width(ctx, rw.ssa().value(x).ty()) else { return false };
            if xw > to { cast_to(rw, op, Cast::Trunc, x, res) } else { cast_to(rw, op, inner, x, res) }
        }
        _ => false,
    }
}

/// llvm.zext
struct ZExt;

impl<'a> Rule<'a> for ZExt {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        // zext (x <s 0) → x >>u (W−1)（单位比较再扩展就是那一位本身，同 LLVM）；W 与结果宽不同时再截 / 扩。
        if let Some(c) = rw.ssa().value(r.arg).defining::<llvm::ICmpOp>()
            && c.predicate == ICmpPredicate::Slt
            && rw.ssa().const_u64(c.rhs) == Some(0)
            && let (Some(w), Some(wr)) = (ctx.scalar_int_width(rw.ssa().value(c.lhs).ty()), ctx.scalar_int_width(r.res))
            && w <= 64
        {
            let ty = rw.ssa().value(c.lhs).ty();
            let k = rw.llvm_const_bits(ctx, w, u64::from(w - 1), At::Before(op));
            let sh = rw.create_value(&llvm::LShrOp { lhs: c.lhs, rhs: k, res: ty, ..Default::default() }, op);
            return match wr.cmp(&w) {
                core::cmp::Ordering::Equal => to_value(rw, op, sh),
                core::cmp::Ordering::Greater => rw.update(op, &llvm::ZExtOp { arg: sh, ..r.clone() }),
                core::cmp::Ordering::Less => rw.replace_with(op, &llvm::TruncOp { arg: sh, res: r.res, ..Default::default() }),
            };
        }
        // zext (trunc x)：x 与结果同类型、截掉的位已知是 0 → x（i64 cttz 截成 i32 又扩回来）
        if let Some(t) = rw.ssa().value(r.arg).defining::<llvm::TruncOp>()
            && rw.ssa().value(t.arg).ty() == r.res
            && let (Some(wx), Some(wn)) = (ctx.scalar_int_width(r.res), ctx.scalar_int_width(rw.ssa().value(r.arg).ty()))
            && maybe_one(rw.ssa(), t.arg, wx, MAYBE_ONE_DEPTH) & !ApInt::low_bits(u64::MAX, wn) == 0
        {
            return to_value(rw, op, t.arg);
        }
        let res = r.res.clone();
        cast(rw, op, Cast::ZExt, r.arg, res)
    }
}

/// llvm.sext
struct SExt;

impl<'a> Rule<'a> for SExt {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = r.res.clone();
        cast(rw, op, Cast::SExt, r.arg, res)
    }
}

/// llvm.trunc
struct Trunc;

impl<'a> Rule<'a> for Trunc {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if let Some(v) = trunc_of_pair(rw.ssa(), r)
        {
            return to_value(rw, op, v);
        }
        // trunc 成 i1 的 select，两边都是 i1 的 zext 或常量：在 i1 上选（Rust 的 bool 以 i8
        // 经过 select：regex 的 `select(x >=u lo, zext(x <=u hi), 0) : i8` 再 trunc，之后 Select 才改得成 and）
        if ctx.scalar_int_width(r.res) == Some(1)
            && let Some(sel) = rw.ssa().value(r.arg).defining::<llvm::SelectOp>()
            && ctx.scalar_int_width(rw.ssa().value(sel.condition).ty()) == Some(1)
        {
            let ssa = rw.ssa();
            // 一边在 i1 上的值：zext i1 取原值；常量取最低位（先记下，再建常量）
            let arm = |v: ValueId| -> Option<Result<ValueId, u64>> {
                if let Some(z) = ssa.value(v).defining::<llvm::ZExtOp>().filter(|z| ctx.scalar_int_width(ssa.value(z.arg).ty()) == Some(1)) {
                    return Some(Ok(z.arg));
                }
                ssa.const_u64(v).map(|c| Err(c & 1))
            };
            if let (Some(t), Some(f)) = (arm(sel.true_value), arm(sel.false_value))
                && (t.is_ok() || f.is_ok())
            {
                let mut get = |a: Result<ValueId, u64>| match a {
                    Ok(v) => v,
                    Err(c) => rw.llvm_const_bits(ctx, 1, c, At::Before(op)),
                };
                let (tv, fv) = (get(t), get(f));
                return rw.replace_with(op, &llvm::SelectOp { condition: sel.condition, true_value: tv, false_value: fv, res: mlircontext::Ty::I1, ..Default::default() });
            }
        }
        let res = r.res.clone();
        cast(rw, op, Cast::Trunc, r.arg, res)
    }
}

/// 拼起来再拆：`x = zext a | (zext b << k)`，`trunc x` 取回 a（a 的宽正好是结果宽、
/// k ≥ 它），`trunc (x >> k)` 取回 b（b 的宽是结果宽、a 的宽 ≤ k）。SROA 把两个 u32 字段合成 i64 槽后留下的
/// （sha1 process 每轮一处：orr x, lo, hi, lsl #32 + lsr #32，同 LLVM InstCombine）
fn trunc_of_pair(ssa: &StaticSingleAssignment<'_>, r: &llvm::TruncOp) -> Option<ValueId> {
    let ctx = ssa.ctx();
    let w = ctx.scalar_int_width(r.res)?;
    let (x, s) = match ssa.value(r.arg).defining::<llvm::LShrOp>() {
        Some(sh) => (sh.lhs, ssa.const_u64(sh.rhs)?),
        None => (r.arg, 0),
    };
    let o = ssa.value(x).defining::<llvm::OrOp>()?;
    let zext = |v: ValueId| ssa.value(v).defining::<llvm::ZExtOp>().map(|z| z.arg);
    for (lo, hi) in [(o.lhs, o.rhs), (o.rhs, o.lhs)] {
        let Some(a) = zext(lo) else { continue };
        let Some(sh) = ssa.value(hi).defining::<llvm::ShlOp>() else { continue };
        let (Some(b), Some(k)) = (zext(sh.lhs), ssa.const_u64(sh.rhs)) else { continue };
        let (wa, wb, wx) = (ctx.scalar_int_width(ssa.value(a).ty())?, ctx.scalar_int_width(ssa.value(b).ty())?, ctx.scalar_int_width(ssa.value(x).ty())?);
        // b 整个放得下（左移没挤掉 b 的高位）
        if k + u64::from(wb) > u64::from(wx) {
            continue;
        }
        if s == 0 && wa == w && u64::from(w) <= k {
            return Some(a);
        }
        if s == k && wb == w && u64::from(wa) <= k {
            return Some(b);
        }
    }
    None
}

/// `raw_constant_indices` 里表示"这一位用动态下标"的值
const DYNAMIC: i64 = i32::MIN as i64;

/// llvm.getelementptr：常量偏移的一串 `getelementptr` 换成基址（偏移 0）或一个按字节的 `getelementptr i8 base[off]`
/// （偏移与指针宽度无关时；地址分解见别名层 `decompose`）
struct Gep;

impl<'a> Rule<'a> for Gep {
    type Root = llvm::GEPOp;

    fn rewrite(&self, r: &llvm::GEPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let (base, off) = crate::analysis::decompose(ssa, ssa.op(op).results()[0]);
        if base == ssa.op(op).results()[0] {
            return false;
        }
        if off == 0 {
            return to_value(rw, op, base);
        }
        // 已经是 `i8 base[off]`
        let byte = matches!(ctx.attr_data(r.elem_type), AttrData::Type(t) if ctx.scalar_int_width(*t) == Some(8));
        let one = matches!(ctx.attr_data(r.raw_constant_indices), AttrData::DenseArray { values, .. } if values.len() == 1);
        if byte && one && r.dynamic_indices.is_empty() && r.base == base {
            return false;
        }
        if !i32::try_from(off).is_ok_and(|o| i64::from(o) != DYNAMIC) {
            return false;
        }
        let new = llvm::GEPOp {
            base,
            dynamic_indices: Vec::new(),
            raw_constant_indices: ctx.dense_array(32, &[off]),
            elem_type: ctx.attr(AttrData::Type(Ty::I8)),
            // 合并了几层时不保留不回绕标志
            no_wrap_flags: if r.base == base { r.no_wrap_flags.clone() } else { None },
            ..r.clone()
        };
        rw.replace_with(op, &new)
    }
}

/// llvm.getelementptr：唯一的下标是 `add x, C`（C 常量）时拆成 `gep i8 (gep base[x])[C × 元素大小]`（同 LLVM InstCombine 把
/// 常量偏移从下标里分出来）：`base[x]` 与别处同样的地址经 CSE 合成一个，剩下的常量字节偏移由选指令折进访存
/// （drift::create_run 的 `a[i]` / `a[i - 1]`：`ldr w, [x]` + `ldur w, [x, #-16]`，不再各算一次地址）。
/// 里层不保留不回绕标志（`base[x]` 本身未必在界内）。
struct GepSplitConst;

impl<'a> Rule<'a> for GepSplitConst {
    type Root = llvm::GEPOp;

    fn rewrite(&self, r: &llvm::GEPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let single_dynamic = matches!(ctx.attr_data(r.raw_constant_indices), AttrData::DenseArray { values, .. } if values.len() == 1 && values[0] == DYNAMIC);
        let [idx] = r.dynamic_indices[..] else { return false };
        if !single_dynamic {
            return false;
        }
        let Some(a) = ssa.value(idx).defining::<llvm::AddOp>() else { return false };
        let Some(w) = ctx.scalar_int_width(ssa.value(idx).ty()) else { return false };
        // 有符号的常量（下标按有符号扩展）
        let sext = |c: u64| if w >= 64 { c as i64 } else { ((c << (64 - w)) as i64) >> (64 - w) };
        let (x, c) = match (ssa.const_u64(a.lhs), ssa.const_u64(a.rhs)) {
            (_, Some(c)) => (a.lhs, sext(c)),
            (Some(c), None) => (a.rhs, sext(c)),
            _ => return false,
        };
        // 只在拆出来的 `base[x]` 别处已经有（同基址、同元素类型、下标就是 `x`）时拆：拆完与它合成一个才省；
        // 没有时只是多一层地址，偏移折不进使用者（地址被传出去、比较）就多一条 `add`
        let twin = ssa.value(x).uses().iter().any(|u| {
            u.op != op
                && ssa.op(u.op).get::<llvm::GEPOp>().is_some_and(|g| {
                    g.base == r.base && g.dynamic_indices[..] == [x] && g.elem_type == r.elem_type && g.raw_constant_indices == r.raw_constant_indices
                })
        });
        if !twin {
            return false;
        }
        let AttrData::Type(t) = ctx.attr_data(r.elem_type) else { return false };
        let Some(size) = crate::layout::size_of(ctx, &crate::layout::LlvmLayout::<crate::layout::P64>::new(), *t) else { return false };
        // 元素 1 / 2 / 4 / 8 字节时访存本来就能用按宽度缩放的寄存器下标（`ldr w, [x, i, lsl #2]`），不用单独算地址；拆了反而
        // 多一个活得更久的地址（miniz decompress 的字节数组多出 add + 溢出）。只拆没有这种寻址的（create_run 的 16 字节）
        if matches!(size, 1 | 2 | 4 | 8) {
            return false;
        }
        let Some(off) = c.checked_mul(size as i64).and_then(|o| i32::try_from(o).ok()).filter(|&o| i64::from(o) != DYNAMIC && o != 0) else { return false };
        let inner = llvm::GEPOp { dynamic_indices: alloc::vec![x], no_wrap_flags: None, ..r.clone() };
        let p = rw.create_value(&inner, op);
        let outer = llvm::GEPOp {
            base: p,
            dynamic_indices: Vec::new(),
            raw_constant_indices: ctx.dense_array(32, &[off]),
            elem_type: ctx.attr(AttrData::Type(Ty::I8)),
            no_wrap_flags: None,
            ..r.clone()
        };
        rw.replace_with(op, &outer)
    }
}

/// 值 `v` 经入边 `from → to` 送进来时，那条边的分支条件给出的无符号范围（下界，上界）；`from` 以 `llvm.br` 结束且只有一个前驱时
/// 往上看前驱的条件（v 是 `from` 的块参数时换成前驱送进来的实参），至多 3 层
fn edge_bounds(ssa: &StaticSingleAssignment<'_>, mut from: mlircontext::BlockId, mut to: mlircontext::BlockId, mut v: ValueId, w: u32) -> (u64, u64) {
    let top = ApInt::low_bits(u64::MAX, w);
    for _ in 0..3 {
        let Some(t) = ssa.block(from).last_op() else { break };
        if let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() {
            if cb.true_dest == cb.false_dest {
                break;
            }
            let taken = cb.true_dest == to;
            let Some(ic) = ssa.value(cb.condition).defining::<llvm::ICmpOp>() else { break };
            let (p, k) = if ic.lhs == v {
                match ssa.const_u64(ic.rhs) {
                    Some(k) => (ic.predicate, k),
                    None => break,
                }
            } else if ic.rhs == v {
                match ssa.const_u64(ic.lhs) {
                    Some(k) => (ic.predicate.swapped(), k),
                    None => break,
                }
            } else {
                break;
            };
            let p = if taken { p } else { p.inverse() };
            return match p {
                ICmpPredicate::Ult if k > 0 => (0, k - 1),
                ICmpPredicate::Ule => (0, k),
                ICmpPredicate::Ugt if k < top => (k + 1, top),
                ICmpPredicate::Uge => (k, top),
                ICmpPredicate::Eq => (k, k),
                _ => (0, top),
            };
        }
        if !ssa.op(t).is::<llvm::BrOp>() {
            break;
        }
        let [u] = ssa.block(from).preds() else { break };
        let Some(pb) = ssa.op(u.op).parent_block() else { break };
        // v 是 `from` 的块参数时换成前驱送进来的实参；别的块的参数（含函数参数）原样往上
        if let mlircontext::Def::Arg(b, i) = ssa.value(v).def()
            && b == from
        {
            let ops = if let Some(br) = ssa.op(u.op).get::<llvm::BrOp>() {
                br.dest_operands
            } else if let Some(cb) = ssa.op(u.op).get::<llvm::CondBrOp>() {
                if cb.true_dest == from && cb.false_dest != from { cb.true_dest_operands } else if cb.false_dest == from && cb.true_dest != from { cb.false_dest_operands } else { break }
            } else {
                break;
            };
            let Some(&nv) = ops.get(i as usize) else { break };
            v = nv;
        }
        to = from;
        from = pb;
    }
    (0, top)
}

/// `a` 是块参数、和常量 `c` 做无符号比较 `p`：每条入边上送进来的值的范围都使比较同真 / 同假时给出结果
fn edge_range_fold(ssa: &StaticSingleAssignment<'_>, p: ICmpPredicate, a: ValueId, c: u64, w: u32) -> Option<bool> {
    if !matches!(p, ICmpPredicate::Ult | ICmpPredicate::Ule | ICmpPredicate::Ugt | ICmpPredicate::Uge) || w > 64 {
        return None;
    }
    let mlircontext::Def::Arg(b, i) = ssa.value(a).def() else { return None };
    let preds = ssa.block(b).preds();
    if preds.is_empty() || preds.len() > 8 {
        return None;
    }
    let mut out: Option<bool> = None;
    for u in preds {
        let pb = ssa.op(u.op).parent_block()?;
        let ops = if let Some(br) = ssa.op(u.op).get::<llvm::BrOp>() {
            br.dest_operands
        } else if let Some(cb) = ssa.op(u.op).get::<llvm::CondBrOp>() {
            if cb.true_dest == b && cb.false_dest != b { cb.true_dest_operands } else if cb.false_dest == b && cb.true_dest != b { cb.false_dest_operands } else { return None }
        } else {
            return None;
        };
        let v = *ops.get(i as usize)?;
        let (lo, hi) = edge_bounds(ssa, pb, b, v, w);
        let r = match p {
            ICmpPredicate::Ult if hi < c => true,
            ICmpPredicate::Ult if lo >= c => false,
            ICmpPredicate::Ule if hi <= c => true,
            ICmpPredicate::Ule if lo > c => false,
            ICmpPredicate::Ugt if lo > c => true,
            ICmpPredicate::Ugt if hi <= c => false,
            ICmpPredicate::Uge if lo >= c => true,
            ICmpPredicate::Uge if hi < c => false,
            _ => return None,
        };
        if out.is_some_and(|o| o != r) {
            return None;
        }
        out = Some(r);
    }
    out
}


/// `v` 是 `x >>u (W−1)`（W 是 x 的位宽，不超过 64）：返回 x
fn sign_bit_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<ValueId> {
    let ctx = ssa.ctx();
    let sh = ssa.value(v).defining::<llvm::LShrOp>()?;
    let w = ctx.scalar_int_width(ssa.value(sh.lhs).ty()).filter(|&w| w <= 64)?;
    (ssa.const_u64(sh.rhs) == Some(u64::from(w - 1))).then_some(sh.lhs)
}

/// llvm.bitcast：到同类型、或转回原类型；整数常量转成 f32 / f64 时直接成浮点常量（同 LLVM 常量折叠；位型写成十六进制
/// 字面量 `0x7FE0000000000000`）。libm exp 里 scalbn 的 0x1p1023 等写成 `f64::from_bits(常量)`：bitcast 留在分支前的块里，
/// 物化常量（`llvm-remat-constants`）只把整数常量挪到它旁边，热路径每次调用都多算 6 条；折成浮点常量后按用处所在的块物化
struct Bitcast;

impl<'a> Rule<'a> for Bitcast {
    type Root = llvm::BitcastOp;

    fn rewrite(&self, r: &llvm::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if rw.ssa().value(r.arg).ty() == r.res {
            return to_value(rw, op, r.arg);
        }
        if let Some(b) = rw.ssa().value(r.arg).defining::<llvm::BitcastOp>()
            && rw.ssa().value(b.arg).ty() == r.res
        {
            return to_value(rw, op, b.arg);
        }
        // 只折同宽的整数 → f32 / f64
        if !matches!(
            (ctx.ty_data(r.res), ctx.scalar_int_width(rw.ssa().value(r.arg).ty())),
            (TypeData::Float(mlircontext::FloatKind::F64), Some(64)) | (TypeData::Float(mlircontext::FloatKind::F32), Some(32))
        ) {
            return false;
        }
        let Some(bits) = rw.ssa().const_u64(r.arg) else { return false };
        let TypeData::Float(kind) = ctx.ty_data(r.res) else { return false };
        let Some(f) = mlirformat::ApFloat::from_bits(*kind, bits) else { return false };
        let value = Const::scalar(Scalar::Float(f), r.res.clone()).into_attr(ctx);
        rw.replace_with(op, &llvm::ConstantOp { value, res: r.res, ..Default::default() })
    }
}

/// llvm.ptrtoint：空指针是 0
struct PtrToInt;

impl<'a> Rule<'a> for PtrToInt {
    type Root = llvm::PtrToIntOp;

    fn rewrite(&self, r: &llvm::PtrToIntOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(w) = ctx.scalar_int_width(r.res) else { return false };
        if rw.ssa().value(r.arg).defining::<llvm::ZeroOp>().is_none() {
            return false;
        }
        to_const(rw, op, w, 0)
    }
}

/// llvm.inttoptr：`inttoptr(ptrtoint p)` → `p`（指针类型相同、整数是 64 位；同 LLVM InstCombine 折往返）。闭包按 `&mut` 捕获的
/// 局部变量的指针经整数槽转一圈（`Map<Range, 闭包>` 的状态被 SROA 拆成 i64 片）后，别名分析、SROA 都认不出它指向哪个 alloca：
/// bench 的 input() 里 xorshift 的 x 因此每圈读一次写三次栈
struct IntToPtr;

impl<'a> Rule<'a> for IntToPtr {
    type Root = llvm::IntToPtrOp;

    fn rewrite(&self, r: &llvm::IntToPtrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let Some(p) = ssa.value(r.arg).defining::<llvm::PtrToIntOp>() else { return false };
        if ctx.scalar_int_width(ssa.value(r.arg).ty()) != Some(64) || ssa.value(p.arg).ty() != r.res || r.dereferenceable.is_some() {
            return false;
        }
        to_value(rw, op, p.arg)
    }
}

/// 上游 `matchFunnelShift` 的常量情形：`or (shl x, c), (lshr x, w - c)` → `llvm.intr.fshl(x, x, c)`（循环移位；
/// 两边可以交换，`0 < c < w`）
struct FunnelShift;

impl<'a> Rule<'a> for FunnelShift {
    type Root = llvm::OrOp;

    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(w) = ctx.scalar_int_width(r.res) else { return false };
        let ssa = rw.ssa();
        let shl = |v: ValueId| ssa.value(v).defining::<llvm::ShlOp>().and_then(|s| Some((s.lhs, ssa.const_u64(s.rhs)?)));
        let lshr = |v: ValueId| ssa.value(v).defining::<llvm::LShrOp>().and_then(|s| Some((s.lhs, ssa.const_u64(s.rhs)?)));
        let pair = |a: ValueId, b: ValueId| -> Option<(ValueId, u64)> {
            let (x, c) = shl(a)?;
            let (y, d) = lshr(b)?;
            (x == y && c > 0 && c < u64::from(w) && c + d == u64::from(w)).then_some((x, c))
        };
        let Some((x, c)) = pair(r.lhs, r.rhs).or_else(|| pair(r.rhs, r.lhs)) else { return false };
        let res = r.res.clone();
        let amount = rw.llvm_const_bits(ctx, w, c, At::Before(op));
        rw.replace_with(op, &llvm::FshlOp { a: x, b: x, c: amount, res: res, ..Default::default() })
    }
}

/// 登记全部规则
/// gep 带 inbounds 标志
fn gep_inbounds(ctx: &Context, g: &llvm::GEPOp) -> bool {
    g.no_wrap_flags.and_then(|a| ctx.attr_data(a).as_i64()).is_some_and(|b| b & 1 != 0)
}

/// op `o` 所在的函数允许 null 是合法地址（`null_pointer_is_valid`），或指针不在地址空间 0：这时 inbounds gep / 可解引用的读
/// 推不出非空
fn null_valid(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    if ssa.op(o).results().iter().any(|&r| LlvmPtr::of(ssa.value(r).ty(), ctx).map(|p| p.space) != Some(0)) {
        return true;
    }
    let mut cur = ssa.op(o).parent_block().and_then(|b| ssa.block(b).parent_op());
    for _ in 0..8 {
        let Some(f) = cur else { return true };
        if ssa.op(f).is::<llvm::LLVMFuncOp>() {
            return llvm::LLVMFuncOp::passthrough_of(ssa, f).is_some_and(|a| alloc::format!("{a:?}").contains("null_pointer_is_valid"));
        }
        cur = ssa.op(f).parent_block().and_then(|b| ssa.block(b).parent_op());
    }
    true
}

/// [`known_nonnull`] 看的层数
const NONNULL_DEPTH: u32 = 8;

/// 指针 `p` 一定不是 null（同 LLVM isKnownNonZero 对指针）：`alloca`、全局量地址、带 `llvm.nonnull` 的参数、非空指针上
/// inbounds 的 gep、两臂都非空的 select、各入边都非空的块参数（在环上按归纳法：先假定自己非空）
fn known_nonnull(rw: &Rewriter<'_, '_>, p: ValueId, depth: u32, seen: &mut Vec<ValueId>) -> bool {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    if seen.contains(&p) {
        return true;
    }
    if depth == 0 {
        return false;
    }
    match ssa.value(p).def() {
        mlircontext::Def::Result(o, _) => {
            let x = ssa.op(o);
            if x.is::<llvm::AllocaOp>() || x.is::<llvm::AddressOfOp>() {
                return true;
            }
            if let Some(g) = x.get::<llvm::GEPOp>().filter(|g| gep_inbounds(ctx, g)) {
                // inbounds 的 gep 有非零常量偏移时结果一定非空（同 LLVM isKnownNonZero：从 null 出发、偏移非零的 inbounds gep
                // 是 poison）——BTreeMap 节点 keys 的地址是节点指针 + 360，遍历器的 select(c, null, p) 与 0 比因此折成 c
                if !null_valid(ssa, o)
                    && g.dynamic_indices.is_empty()
                    && crate::analysis::ptr_offset(ssa, p, g.base).is_some_and(|o| o != 0)
                {
                    return true;
                }
                return known_nonnull(rw, g.base, depth - 1, seen);
            }
            // 带 dereferenceable（不是 or_null）的读读出来的指针非空（引用 / Box / NonNull 的读）
            if x.get::<llvm::LoadOp>().and_then(|l| l.dereferenceable).is_some_and(|d| !d.mayBeNull) && !null_valid(ssa, o) {
                return true;
            }
            if let Some(sel) = x.get::<llvm::SelectOp>() {
                return known_nonnull(rw, sel.true_value, depth - 1, seen) && known_nonnull(rw, sel.false_value, depth - 1, seen);
            }
            false
        }
        mlircontext::Def::Arg(b, i) => {
            let blk = ssa.block(b);
            let preds = blk.preds();
            if preds.is_empty() {
                // 函数参数
                let Some(AttrData::Array(all)) = blk.parent_op().and_then(|f| llvm::LLVMFuncOp::arg_attrs_of(ssa, f)).map(|x| ctx.attr_data(x)) else { return false };
                return matches!(all.get(i as usize).map(|x| ctx.attr_data(*x)), Some(AttrData::Dict(d)) if d.iter().any(|n| ctx.sym_str(n.0) == "llvm.nonnull"));
            }
            seen.push(p);
            let ok = preds.iter().all(|u| match rw.behaviors().branch().operands(ssa, u.op, u.index as usize) {
                Some(ops) => ops.get(i as usize).is_some_and(|&v| known_nonnull(rw, v, depth - 1, seen)),
                None => false,
            });
            seen.pop();
            ok
        }
        _ => false,
    }
}

/// 判空穿过 inbounds 的 gep（同 LLVM foldGEPICmp：inbounds 的 gep 只有基址为 null 时结果才可能是 null）：
/// `icmp eq/ne/ule/ugt (ptrtoint (gep inbounds p, ..)), 0` → 同样比 `ptrtoint p`。hashbrown 查找里
/// `Option<Bucket>` 判空的基址是表的 ctrl 指针，剥掉后循环不变、LICM 提出去；基址是栈槽时随后折成常量
struct GepNull;

impl<'a> Rule<'a> for GepNull {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use ICmpPredicate as P;
        let ssa = rw.ssa();
        if !matches!(r.predicate, P::Eq | P::Ne | P::Ule | P::Ugt) || ssa.const_u64(r.rhs) != Some(0) {
            return false;
        }
        let Some(pi) = ssa.value(r.lhs).defining::<llvm::PtrToIntOp>() else { return false };
        let is_null = matches!(r.predicate, P::Eq | P::Ule);
        // 一定非空：判空折成常量
        if known_nonnull(rw, pi.arg, NONNULL_DEPTH, &mut Vec::new()) {
            return to_const(rw, op, 1, u64::from(!is_null));
        }
        // select c, null, x（x 非空）判空 → c；select c, x, null → !c（Option<&T> 的空指针判别：切片迭代器到头时传 null）
        if let Some(sel) = ssa.value(pi.arg).defining::<llvm::SelectOp>() {
            let null = |v: ValueId| ssa.value(v).defining::<llvm::ZeroOp>().is_some();
            let arm = if null(sel.true_value) && known_nonnull(rw, sel.false_value, NONNULL_DEPTH, &mut Vec::new()) {
                Some(true)
            } else if null(sel.false_value) && known_nonnull(rw, sel.true_value, NONNULL_DEPTH, &mut Vec::new()) {
                Some(false)
            } else {
                None
            };
            if let Some(null_when_true) = arm {
                // 判空：条件选中 null 那边时为真；判非空反过来
                if null_when_true == is_null {
                    return to_value(rw, op, sel.condition);
                }
                let t = rw.llvm_const_bits(ctx, 1, 1, At::Before(op));
                return rw.replace_with(op, &llvm::XOrOp { lhs: sel.condition, rhs: t, res: mlircontext::Ty::I1, ..Default::default() });
            }
        }
        let ssa = rw.ssa();
        let mut p = pi.arg;
        while let Some(g) = ssa.value(p).defining::<llvm::GEPOp>().filter(|g| gep_inbounds(ctx, g)) {
            p = g.base;
        }
        if p == pi.arg {
            return false;
        }
        let lhs = rw.create_value(&llvm::PtrToIntOp { arg: p, res: pi.res, ..Default::default() }, op);
        rw.update(op, &llvm::ICmpOp { lhs, ..r.clone() })
    }
}

/// `m = select (icmp ult/ule/ugt/uge a, b), a, b` 是 umin / umax（也认 select 两臂对调）：无符号的 min 与 max 和两边比，
/// 结果一定（`min(a, b) ≤u a`、`max(a, b) ≥u a` 等；chunks(16) 的 `min(len, 16) > len` 越界检查）
struct MinMaxCmp;

impl<'a> Rule<'a> for MinMaxCmp {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use ICmpPredicate as P;
        let ssa = rw.ssa();
        // （min 还是 max，两边）
        let mm = |v: ValueId| -> Option<(bool, ValueId, ValueId)> {
            let s = ssa.value(v).defining::<llvm::SelectOp>()?;
            let c = ssa.value(s.condition).defining::<llvm::ICmpOp>()?;
            let (a, b) = (c.lhs, c.rhs);
            let lt = match c.predicate {
                P::Ult | P::Ule => true,
                P::Ugt | P::Uge => false,
                _ => return None,
            };
            // select c, a, b：c 是 a < b 时为 min；select c, b, a 反过来
            if (s.true_value, s.false_value) == (a, b) {
                Some((lt, a, b))
            } else if (s.true_value, s.false_value) == (b, a) {
                Some((!lt, a, b))
            } else {
                None
            }
        };
        let (m, x, pred) = if let Some(t) = mm(r.lhs) { (t, r.rhs, r.predicate) } else if let Some(t) = mm(r.rhs) { (t, r.lhs, r.predicate.swapped()) } else { return false };
        let (is_min, a, b) = m;
        if x != a && x != b {
            return false;
        }
        // m pred x：min ≤ x、max ≥ x 恒真
        let v = match (is_min, pred) {
            (true, P::Ule) | (false, P::Uge) => 1,
            (true, P::Ugt) | (false, P::Ult) => 0,
            _ => return false,
        };
        to_const(rw, op, 1, v)
    }
}

/// 三路比较（Rust `Ord::cmp` 的 `(a > b) as i8 - (a < b) as i8`）再与 -1 / 0 / 1 比：一次比较（同 LLVM InstCombine
/// 对 `sub (zext (icmp ugt)), (zext (icmp ult))` 的折叠）。`== -1` → `a < b`、`== 0` → `a == b`、`== 1` → `a > b`，ne 取反；
/// 有符号的同理。bsearch 的二分循环每圈少 5 条
struct ThreeWay;

impl<'a> Rule<'a> for ThreeWay {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use ICmpPredicate as P;
        let ssa = rw.ssa();
        if !matches!(r.predicate, P::Eq | P::Ne) {
            return false;
        }
        let cmp_of = |v: ValueId| ssa.value(v).defining::<llvm::ZExtOp>().and_then(|z| ssa.value(z.arg).defining::<llvm::ICmpOp>());
        // `zext (a < b) == zext (a > b)`（次序任意）：两者不会同时成立，相等只在两者都假时——就是 a == b（bsearch 查找结尾；
        // LLVM 先认成 ucmp / scmp 再化简）
        if let (Some(p), Some(q)) = (cmp_of(r.lhs), cmp_of(r.rhs)) {
            let norm = |c: &llvm::ICmpOp| match c.predicate {
                P::Ult => Some((c.lhs, c.rhs, false)),
                P::Ugt => Some((c.rhs, c.lhs, false)),
                P::Slt => Some((c.lhs, c.rhs, true)),
                P::Sgt => Some((c.rhs, c.lhs, true)),
                _ => None,
            };
            // 都化成 x < y 的形式：同一对操作数、同符号、方向相反（一个是 x < y，另一个是 y < x）
            if let (Some((x1, y1, s1)), Some((x2, y2, s2))) = (norm(&p), norm(&q))
                && s1 == s2
                && (x1, y1) == (y2, x2)
                && x1 != y1
            {
                let pred = if r.predicate == P::Eq { P::Eq } else { P::Ne };
                return rw.update(op, &llvm::ICmpOp { lhs: x1, rhs: y1, predicate: pred, ..r.clone() });
            }
        }
        let (Some(w), Some(c)) = (ctx.scalar_int_width(ssa.value(r.lhs).ty()), ssa.const_u64(r.rhs)) else { return false };
        let Some(sub) = ssa.value(r.lhs).defining::<llvm::SubOp>() else { return false };
        let (Some(g), Some(l)) = (cmp_of(sub.lhs), cmp_of(sub.rhs)) else { return false };
        let (x, y) = (g.lhs, g.rhs);
        let signed = match (g.predicate, l.predicate) {
            (P::Ugt, P::Ult) => false,
            (P::Sgt, P::Slt) => true,
            _ => return false,
        };
        // l 也要是 x < y（或写成 y > x 的不认）
        if (l.lhs, l.rhs) != (x, y) {
            return false;
        }
        let (lt, gt) = if signed { (P::Slt, P::Sgt) } else { (P::Ult, P::Ugt) };
        let eq = r.predicate == P::Eq;
        let pred = if c == ApInt::low_bits(u64::MAX, w) {
            if eq { lt } else if signed { P::Sge } else { P::Uge }
        } else if c == 0 {
            if eq { P::Eq } else { P::Ne }
        } else if c == 1 {
            if eq { gt } else if signed { P::Sle } else { P::Ule }
        } else {
            // 三路比较只会是 -1 / 0 / 1：其余常量 eq 恒假、ne 恒真
            return to_const(rw, op, 1, u64::from(!eq));
        };
        rw.update(op, &llvm::ICmpOp { lhs: x, rhs: y, predicate: pred, ..r.clone() })
    }
}

fn register(t: &mut RuleTable) {
    t.add(Add).add(Sub).add(Mul).add(And).add(Or).add(Xor).add(Shl).add(LShr).add(AShr).add(UDiv).add(SDiv).add(URem).add(SRem);
    t.add(ICmpThreeWay);
    t.add(ICmpEdgeRange);
    t.add(ICmpSignBit);
    t.add(ICmpPtrSameBase).add(ICmpGepZero).add(ICmpConstFold).add(ICmpSameOperand).add(ICmpKnownLowZeros).add(ICmpUSubSatZero).add(ICmpSelectZero);
    t.add(ICmpConstToRhs).add(ICmpSelectSplit).add(ICmpSubZero).add(ICmpAllocaNonZero).add(ICmpCanonicalizeConst).add(ICmpZero);
    t.add(GepNull).add(ThreeWay).add(MinMaxCmp).add(Select).add(ZExt).add(SExt).add(Trunc).add(Gep).add(Bitcast).add(PtrToInt).add(IntToPtr).add(FunnelShift);
    t.add(GepSplitConst);
    t.add(SplatOfExtract);
    t.add(InsertChainSplat);
    t.add(ICmpBitEqMask);
    super::simplify_cfg::register(t);
    super::memory::register(t);
}

#[cfg(test)]
mod tests {
    use mlircontext::StaticSingleAssignment;
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use crate::{InstCombine, PassCx, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(InstCombine::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 压缩编码的 enum 判别式：`select (x ule 9), zext x, 0x110000` 与 0x110000 比——真臂按位不可能等于它，折成 `!(x ule 9)`
    #[test]
    fn icmp_eq_select_arm_known() {
        let src = r#"llvm.func @f(%c: i8) -> i1 {
  %k = llvm.mlir.constant(-48 : i8) : i8
  %m = llvm.mlir.constant(9 : i8) : i8
  %d = llvm.mlir.constant(1114112 : i32) : i32
  %x = llvm.add %c, %k : i8
  %t = llvm.icmp "ule" %x, %m : i8
  %z = llvm.zext %x : i8 to i32
  %s = llvm.select %t, %z, %d : i1, i32
  %r = llvm.icmp "eq" %s, %d : i32
  llvm.return %r : i1
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.select") && !got.contains(r#"icmp "eq""#), "{got}");
    }

    /// 数组 IntoIter 的 `end - start > 0` 化成 `start != end`
    #[test]
    fn sub_gt_zero_is_ne() {
        let src = r#"llvm.func @f(%i: i64) -> i1 {
  %c4 = llvm.mlir.constant(4 : i64) : i64
  %z = llvm.mlir.constant(0 : i64) : i64
  %d = llvm.sub %c4, %i : i64
  %c = llvm.icmp "ugt" %d, %z : i64
  llvm.return %c : i1
}
"#;
        let got = run(src);
        assert!(got.contains(r#"llvm.icmp "ne""#) && !got.contains("llvm.sub"), "{got}");
    }

    /// 栈上槽的地址判空（切片迭代器的 `ptrtoint <= 0`）折成假
    #[test]
    fn alloca_addr_not_null() {
        let src = r#"llvm.func @f() -> i1 {
  %n = llvm.mlir.constant(16 : i64) : i64
  %z = llvm.mlir.constant(0 : i64) : i64
  %a = llvm.alloca %n x i8 : (i64) -> !llvm.ptr
  %p = llvm.ptrtoint %a : !llvm.ptr to i64
  %c = llvm.icmp "ule" %p, %z : i64
  llvm.return %c : i1
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.icmp"), "{got}");
    }

    /// 循环里逐字节写满的 [u8; 4]（op_bswap 的 from_be_bytes）：sroa 把上一圈的字 %p 一层层用掩码清掉再 or 进新字节，
    /// and 推过 or 后 %p 的位全被清光——结果与 %p 无关，剩下读合并认得的 or 树
    #[test]
    fn carried_word_masked_out() {
        let src = r#"llvm.func @f(%p: i32, %b0: i8, %b1: i8, %b2: i8, %b3: i8) -> i32 {
  %m0 = llvm.mlir.constant(-256 : i32) : i32
  %m1 = llvm.mlir.constant(-65281 : i32) : i32
  %m2 = llvm.mlir.constant(-16711681 : i32) : i32
  %m3 = llvm.mlir.constant(16777215 : i32) : i32
  %c8 = llvm.mlir.constant(8 : i32) : i32
  %c16 = llvm.mlir.constant(16 : i32) : i32
  %c24 = llvm.mlir.constant(24 : i32) : i32
  %a0 = llvm.and %p, %m0 : i32
  %z0 = llvm.zext %b0 : i8 to i32
  %o0 = llvm.or %a0, %z0 : i32
  %a1 = llvm.and %o0, %m1 : i32
  %z1 = llvm.zext %b1 : i8 to i32
  %s1 = llvm.shl %z1, %c8 : i32
  %o1 = llvm.or %a1, %s1 : i32
  %a2 = llvm.and %o1, %m2 : i32
  %z2 = llvm.zext %b2 : i8 to i32
  %s2 = llvm.shl %z2, %c16 : i32
  %o2 = llvm.or %a2, %s2 : i32
  %a3 = llvm.and %o2, %m3 : i32
  %z3 = llvm.zext %b3 : i8 to i32
  %s3 = llvm.shl %z3, %c24 : i32
  %o3 = llvm.or %a3, %s3 : i32
  llvm.return %o3 : i32
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.and"), "{got}");
    }

    /// u64::from_le_bytes 的 8 字节 or 树里夹着 sroa 插入的 and 掩码（清的位本来就是 0）：要看到 or 树底才知道多余（op_add64）
    #[test]
    fn deep_or_tree_masks_dropped() {
        let src = r#"llvm.func @f(%b0: i8, %b1: i8, %b2: i8, %b3: i8, %b4: i8, %b5: i8, %b6: i8, %b7: i8) -> i64 {
  %c8 = llvm.mlir.constant(8 : i64) : i64
  %c16 = llvm.mlir.constant(16 : i64) : i64
  %c24 = llvm.mlir.constant(24 : i64) : i64
  %c32 = llvm.mlir.constant(32 : i64) : i64
  %c40 = llvm.mlir.constant(40 : i64) : i64
  %c48 = llvm.mlir.constant(48 : i64) : i64
  %c56 = llvm.mlir.constant(56 : i64) : i64
  %m6 = llvm.mlir.constant(-71776119061217281 : i64) : i64
  %m7 = llvm.mlir.constant(72057594037927935 : i64) : i64
  %z0 = llvm.zext %b0 : i8 to i64
  %z1 = llvm.zext %b1 : i8 to i64
  %s1 = llvm.shl %z1, %c8 : i64
  %o1 = llvm.or %z0, %s1 : i64
  %z2 = llvm.zext %b2 : i8 to i64
  %s2 = llvm.shl %z2, %c16 : i64
  %o2 = llvm.or %o1, %s2 : i64
  %z3 = llvm.zext %b3 : i8 to i64
  %s3 = llvm.shl %z3, %c24 : i64
  %o3 = llvm.or %o2, %s3 : i64
  %z4 = llvm.zext %b4 : i8 to i64
  %s4 = llvm.shl %z4, %c32 : i64
  %o4 = llvm.or %o3, %s4 : i64
  %z5 = llvm.zext %b5 : i8 to i64
  %s5 = llvm.shl %z5, %c40 : i64
  %o5 = llvm.or %o4, %s5 : i64
  %z6 = llvm.zext %b6 : i8 to i64
  %s6 = llvm.shl %z6, %c48 : i64
  %a6 = llvm.and %o5, %m6 : i64
  %o6 = llvm.or %a6, %s6 : i64
  %z7 = llvm.zext %b7 : i8 to i64
  %s7 = llvm.shl %z7, %c56 : i64
  %a7 = llvm.and %o6, %m7 : i64
  %o7 = llvm.or %a7, %s7 : i64
  llvm.return %o7 : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.and"), "{got}");
    }

    /// 常量下标的 getelementptr 换成按字节的；同一基址的指针判等、ptrtoint 相减算出常量；类型里有指针的不动
    /// sroa 整数加宽写出的逐字节插入：and(undef, -256) | zext b0，再 and(上一步, -65281) | (zext b1 << 8)。
    /// undef & C → 0，后面的 and 按已知位是多余的，剩下 or 树（读合并认得的形状）
    #[test]
    fn byte_inserts_to_or_tree() {
        let src = r#"llvm.func @f(%b0: i8, %b1: i8) -> i64 {
  %u = llvm.mlir.undef : i64
  %m0 = llvm.mlir.constant(-256 : i64) : i64
  %m1 = llvm.mlir.constant(-65281 : i64) : i64
  %c8 = llvm.mlir.constant(8 : i64) : i64
  %a = llvm.and %u, %m0 : i64
  %z0 = llvm.zext %b0 : i8 to i64
  %o0 = llvm.or %a, %z0 : i64
  %a1 = llvm.and %o0, %m1 : i64
  %z1 = llvm.zext %b1 : i8 to i64
  %s1 = llvm.shl %z1, %c8 : i64
  %o1 = llvm.or %a1, %s1 : i64
  llvm.return %o1 : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.and") && !got.contains("undef") && got.contains("llvm.or"), "{got}");
    }

    #[test]
    fn pointer_folds() {
        let src = r#"llvm.func @f(%p: !llvm.ptr) -> i64 {
  %c2 = llvm.mlir.constant(2 : i64) : i64
  %q = llvm.getelementptr %p[%c2] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<8 x i8>
  %e = llvm.icmp "eq" %p, %q : !llvm.ptr
  %a = llvm.ptrtoint %q : !llvm.ptr to i64
  %b = llvm.ptrtoint %p : !llvm.ptr to i64
  %d = llvm.sub %a, %b : i64
  %z = llvm.zext %e : i1 to i64
  %s = llvm.add %d, %z : i64
  %r = llvm.getelementptr %p[1] : (!llvm.ptr) -> !llvm.ptr, !llvm.ptr
  %v = llvm.load %r : !llvm.ptr -> i64
  %t = llvm.add %s, %v : i64
  llvm.return %t : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: !llvm.ptr) -> i64 {
  %0 = llvm.mlir.constant(16 : i64) : i64
  %1 = llvm.getelementptr %arg0[1] : (!llvm.ptr) -> !llvm.ptr, !llvm.ptr
  %2 = llvm.load %1 : !llvm.ptr -> i64
  %3 = llvm.add %2, %0 : i64
  llvm.return %3 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }

    /// hashbrown 的 h2 铺满 8 字节：or 树换成一次乘法
    #[test]
    fn byte_splat_to_mul() {
        let mut src = alloc::string::String::from("llvm.func @f(%x: i8) -> i64 {\n  %z = llvm.zext %x : i8 to i64\n");
        let mut acc = alloc::string::String::from("%z");
        for k in 1..8 {
            src += &alloc::format!("  %c{k} = llvm.mlir.constant({} : i64) : i64\n  %s{k} = llvm.shl %z, %c{k} : i64\n  %o{k} = llvm.or {acc}, %s{k} : i64\n", 8 * k);
            acc = alloc::format!("%o{k}");
        }
        src += &alloc::format!("  llvm.return {acc} : i64\n}}\n");
        let got = run(&src);
        assert!(!got.contains("llvm.or") && !got.contains("llvm.shl") && got.contains("llvm.mul"), "{got}");
        assert!(got.contains("72340172838076673"), "乘 0x0101010101010101：{got}");
    }

    /// i64 cttz 截成 i32 再零扩展回 i64：结果不超过 64，截断与扩展都去掉
    #[test]
    fn zext_trunc_cttz() {
        let src = r#"llvm.func @f(%x: i64) -> i64 {
  %t = "llvm.intr.cttz"(%x) <{is_zero_poison = true}> : (i64) -> i64
  %a = llvm.trunc %t : i64 to i32
  %b = llvm.zext %a : i32 to i64
  llvm.return %b : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.trunc") && !got.contains("llvm.zext"), "{got}");
    }

    /// 判空穿过 inbounds 的 gep 比基址；不带 inbounds 的不动；非零常量偏移的 inbounds gep 一定非空，判空折成常量（同 LLVM
    /// isKnownNonZero，4f6443542 起默认）
    #[test]
    fn gep_inbounds_null() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %i: i64) -> i1 {
  %z = llvm.mlir.constant(0 : i64) : i64
  %g = llvm.getelementptr inbounds %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<16 x i8>
  %a = llvm.ptrtoint %g : !llvm.ptr to i64
  %c = llvm.icmp "ule" %a, %z : i64
  llvm.return %c : i1
}
llvm.func @g(%p: !llvm.ptr) -> i1 {
  %z = llvm.mlir.constant(0 : i64) : i64
  %h = llvm.getelementptr %p[-16] : (!llvm.ptr) -> !llvm.ptr, i8
  %a = llvm.ptrtoint %h : !llvm.ptr to i64
  %c = llvm.icmp "ule" %a, %z : i64
  llvm.return %c : i1
}
llvm.func @h(%p: !llvm.ptr) -> i1 {
  %z = llvm.mlir.constant(0 : i64) : i64
  %h = llvm.getelementptr inbounds %p[-16] : (!llvm.ptr) -> !llvm.ptr, i8
  %a = llvm.ptrtoint %h : !llvm.ptr to i64
  %c = llvm.icmp "ule" %a, %z : i64
  llvm.return %c : i1
}
"#;
        let got = run(src);
        let (gi, hi) = (got.find("llvm.func @g").expect("@g"), got.find("llvm.func @h").expect("@h"));
        let f = &got[..gi];
        assert!(!f.contains("getelementptr") && f.contains("llvm.ptrtoint %arg0"), "{got}");
        assert!(got[gi..hi].contains("getelementptr"), "{got}");
        let h = &got[hi..];
        assert!(!h.contains("icmp") && h.contains("false"), "{got}");
    }

    /// foldhash 把 u64 拼成 u128（`(x as u128) << 0 | 0`）再取低半 / 高半：低半就是 x，高半是 0
    #[test]
    fn u128_halves_of_zext() {
        let src = r#"llvm.func @f(%x: i64, %s: i64) -> i64 {
  %z0 = llvm.mlir.constant(0 : i128) : i128
  %c64 = llvm.mlir.constant(64 : i128) : i128
  %e = llvm.zext %x : i64 to i128
  %sh = llvm.shl %e, %z0 : i128
  %o = llvm.or %z0, %sh : i128
  %lo = llvm.trunc %o : i128 to i64
  %h = llvm.lshr %o, %c64 : i128
  %hi = llvm.trunc %h : i128 to i64
  %a = llvm.xor %lo, %s : i64
  %b = llvm.xor %hi, %s : i64
  %r = llvm.add %a, %b : i64
  llvm.return %r : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("i128"), "{got}");
        assert_eq!(got.matches("llvm.xor").count(), 1, "高半是 0，只剩 x ^ s：{got}");
    }

    /// `Ord::cmp` 的三路比较与 -1 / 0 / 1 比：各成一次比较（u32 与 i32）
    /// serde_json 的 SWAR：每字节只要 bit7，~(x ^ 0x22…)（合成 x ^ ~0x22…）就是 ~x；三项提公因式成 (a | b | c) & ~x
    #[test]
    fn swar_demanded_not() {
        let got = run(r#"llvm.func @f(%x: i64, %a: i64, %b: i64, %c: i64) -> i64 {
  %m1 = llvm.mlir.constant(-1 : i64) : i64
  %k1 = llvm.mlir.constant(-2459565876494606883 : i64) : i64
  %k2 = llvm.mlir.constant(-6655295901103053917 : i64) : i64
  %hi = llvm.mlir.constant(-9187201950435737472 : i64) : i64
  %n0 = llvm.xor %x, %m1 : i64
  %t0 = llvm.and %a, %n0 : i64
  %n1 = llvm.xor %x, %k1 : i64
  %t1 = llvm.and %b, %n1 : i64
  %n2 = llvm.xor %x, %k2 : i64
  %t2 = llvm.and %c, %n2 : i64
  %o1 = llvm.or %t0, %t1 : i64
  %o2 = llvm.or %t2, %o1 : i64
  %r = llvm.and %o2, %hi : i64
  llvm.return %r : i64
}
"#);
        assert!(!got.contains("-2459565876494606883") && !got.contains("-6655295901103053917"), "xor 常量化成 ~x：{got}");
        assert_eq!(got.matches("llvm.and").count(), 2, "(a | b | c) & ~x 再 & 掩码：{got}");
    }

    /// 所需位上 K 全是 0（0x7f7f…，只要每字节 bit7）：xor 去掉
    #[test]
    fn demanded_xor_dropped() {
        let got = run(r#"llvm.func @f(%x: i64, %a: i64) -> i64 {
  %k = llvm.mlir.constant(9187201950435737471 : i64) : i64
  %hi = llvm.mlir.constant(-9187201950435737472 : i64) : i64
  %n = llvm.xor %x, %k : i64
  %t = llvm.or %a, %n : i64
  %r = llvm.and %t, %hi : i64
  llvm.return %r : i64
}
"#);
        assert!(!got.contains("llvm.xor"), "0x7f7f… 的每字节 bit7 都是 0：{got}");
    }

    /// slice::chunks(16)：块的首尾指针相等（块为空）的判断——p == p + min(len, 16) → min(len, 16) == 0 → len == 0，
    /// 而 len 在进循环与回边上都不为 0（入口 len == 0 的假边、回边 min == len 的假边上传 len - min）：判断折成假
    #[test]
    fn chunk_never_empty() {
        let got = run(r#"llvm.func @g(!llvm.ptr, !llvm.ptr)
llvm.func @f(%p0: !llvm.ptr, %n0: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c16 = llvm.mlir.constant(16 : i64) : i64
  %e = llvm.icmp "eq" %n0, %c0 : i64
  llvm.cond_br %e, ^bb3, ^bb1(%p0, %n0 : !llvm.ptr, i64)
^bb1(%p: !llvm.ptr, %n: i64):
  %lt = llvm.icmp "ult" %n, %c16 : i64
  %m = llvm.select %lt, %n, %c16 : i1, i64
  %q = llvm.getelementptr inbounds|nuw %p[%m] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  %rest = llvm.sub %n, %m : i64
  %empty = llvm.icmp "eq" %p, %q : !llvm.ptr
  llvm.cond_br %empty, ^bb3, ^bb2
^bb2:
  llvm.call @g(%p, %q) : (!llvm.ptr, !llvm.ptr) -> ()
  %last = llvm.icmp "eq" %m, %n : i64
  llvm.cond_br %last, ^bb3, ^bb1(%q, %rest : !llvm.ptr, i64)
^bb3:
  llvm.return
}
"#);
        assert_eq!(got.matches("llvm.icmp").count(), 3, "块为空的判断折掉，剩入口、min 与最后一块：{got}");
    }

    /// select(!c, a, b) → select(c, b, a)，或 !c 本身折成取反的比较：xor 没人用了
    #[test]
    fn select_on_not() {
        let got = run(r#"llvm.func @f(%x: i64, %y: i64, %a: !llvm.ptr, %b: !llvm.ptr) -> !llvm.ptr {
  %t = llvm.mlir.constant(true) : i1
  %c = llvm.icmp "ult" %x, %y : i64
  %n = llvm.xor %c, %t : i1
  %r = llvm.select %n, %a, %b : i1, !llvm.ptr
  llvm.return %r : !llvm.ptr
}
"#);
        assert!(!got.contains("llvm.xor"), "{got}");
        // 两种等价的消法都认：两臂对调（select 规则先到），或 xor (icmp) 先取反谓词、两臂不动（xor 规则先到，同 LLVM）
        assert!(got.contains("%arg3, %arg2") || (got.contains("icmp \"uge\" %arg0, %arg1") && got.contains("%arg2, %arg3")), "两臂对调或谓词取反：{got}");
    }

    /// chunks_exact(8) 的计数：剩余长度从 n - n % 8 起每圈减 8（低 3 位总是 0），`rem >= 8` 成 `rem != 0`
    #[test]
    fn multiple_of_eight_ge_is_ne() {
        let got = run(r#"llvm.func @g()
llvm.func @f(%n: i64) {
  %c7 = llvm.mlir.constant(7 : i64) : i64
  %c8 = llvm.mlir.constant(8 : i64) : i64
  %lo = llvm.and %n, %c7 : i64
  %r0 = llvm.sub %n, %lo : i64
  llvm.br ^bb1(%r0 : i64)
^bb1(%r: i64):
  llvm.call @g() : () -> ()
  %r2 = llvm.sub %r, %c8 : i64
  %more = llvm.icmp "uge" %r2, %c8 : i64
  llvm.cond_br %more, ^bb1(%r2 : i64), ^bb2
^bb2:
  llvm.return
}
"#);
        assert!(got.contains(r#"icmp "ne""#) && !got.contains(r#"icmp "uge""#), "{got}");
    }

    /// hex BytesToHexChars::next：(x + 1) ≤u 0 && zext(x + 1) == 0 → x == -1
    #[test]
    fn icmp_add_one_is_minus_one() {
        let got = run(r#"llvm.func @f(%x: i32) -> i1 {
  %c1 = llvm.mlir.constant(1 : i32) : i32
  %z32 = llvm.mlir.constant(0 : i32) : i32
  %z64 = llvm.mlir.constant(0 : i64) : i64
  %a = llvm.add %x, %c1 : i32
  %e = llvm.zext %a : i32 to i64
  %p = llvm.icmp "ule" %a, %z32 : i32
  %q = llvm.icmp "eq" %e, %z64 : i64
  %r = llvm.and %p, %q : i1
  llvm.return %r : i1
}
"#);
        assert_eq!(got.matches("llvm.icmp").count(), 1, "{got}");
        assert!(got.contains(r#"llvm.icmp "eq" %arg0"#) && got.contains("constant(-1 : i32)") && !got.contains("llvm.and"), "{got}");
    }

    /// `(x op C1) op C2` 合常量：外层的 nsw 不能留（里层没有），两层都 nuw 的留 nuw
    #[test]
    fn reassociate_drops_unproven_flags() {
        let got = run(r#"llvm.func @f(%x: i8) -> i8 {
  %c1 = llvm.mlir.constant(74 : i8) : i8
  %c2 = llvm.mlir.constant(89 : i8) : i8
  %t = llvm.add %x, %c1 : i8
  %r = llvm.add %t, %c2 overflow<nsw> : i8
  llvm.return %r : i8
}
"#);
        assert!(got.contains("constant(-93 : i8)") && !got.contains("overflow"), "{got}");
        let got = run(r#"llvm.func @f(%x: i8) -> i8 {
  %c1 = llvm.mlir.constant(3 : i8) : i8
  %c2 = llvm.mlir.constant(5 : i8) : i8
  %t = llvm.mul %x, %c1 overflow<nuw> : i8
  %r = llvm.mul %t, %c2 overflow<nsw, nuw> : i8
  llvm.return %r : i8
}
"#);
        assert!(got.contains("constant(15 : i8)") && got.contains("overflow<nuw>") && !got.contains("nsw"), "{got}");
    }

    /// 区间：(x >=u 48) && (x <=u 57) → (x - 48) <u 10
    #[test]
    fn range_and_to_sub_ult() {
        let got = run(r#"llvm.func @f(%c: i8) -> i1 {
  %lo = llvm.mlir.constant(48 : i8) : i8
  %hi = llvm.mlir.constant(57 : i8) : i8
  %a = llvm.icmp "uge" %c, %lo : i8
  %b = llvm.icmp "ule" %c, %hi : i8
  %r = llvm.and %a, %b : i1
  llvm.return %r : i1
}
"#);
        assert_eq!(got.matches("llvm.icmp").count(), 1, "{got}");
        assert!(got.contains("constant(10 : i8)") && got.contains(r#"icmp "ult""#), "{got}");
    }

    #[test]
    fn three_way_compare() {
        let src = r#"llvm.func @f(%a: i32, %b: i32) -> i1 {
  %m1 = llvm.mlir.constant(-1 : i8) : i8
  %one = llvm.mlir.constant(1 : i8) : i8
  %g = llvm.icmp "ugt" %a, %b : i32
  %l = llvm.icmp "ult" %a, %b : i32
  %zg = llvm.zext %g : i1 to i8
  %zl = llvm.zext %l : i1 to i8
  %o = llvm.sub %zg, %zl : i8
  %lt = llvm.icmp "eq" %o, %m1 : i8
  %gs = llvm.icmp "sgt" %a, %b : i32
  %ls = llvm.icmp "slt" %a, %b : i32
  %zgs = llvm.zext %gs : i1 to i8
  %zls = llvm.zext %ls : i1 to i8
  %os = llvm.sub %zgs, %zls : i8
  %ngt = llvm.icmp "ne" %os, %one : i8
  %r = llvm.and %lt, %ngt : i1
  llvm.return %r : i1
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.sub") && !got.contains("llvm.zext"), "{got}");
        assert!(got.contains("llvm.icmp \"ult\" %arg0, %arg1") && got.contains("llvm.icmp \"sle\" %arg0, %arg1"), "{got}");
    }

    /// 符号位：`(x >> 63) != 0` 给分支 → `x <s 0`；同一个比较再 zext 成 i64 → `x >> 63` 本身
    #[test]
    fn sign_bit_compare_and_zext() {
        let src = r#"llvm.func @f(%x: i64) -> i64 {
  %c63 = llvm.mlir.constant(63 : i64) : i64
  %z = llvm.mlir.constant(0 : i64) : i64
  %s = llvm.lshr %x, %c63 : i64
  %c = llvm.icmp "ne" %s, %z : i64
  %n = llvm.zext %c : i1 to i64
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.return %n : i64
^bb2:
  llvm.return %z : i64
}
"#;
        let got = run(src);
        assert!(got.contains(r#"llvm.icmp "slt" %arg0"#) && !got.contains("llvm.zext") && !got.contains(r#"icmp "ne""#), "{got}");
    }

    /// libm log1p 入口：`hx <u K || (hx >> 31) != 0` → `hx <s K`；反过来的与 → `hx >=s K`；K 的最高位为 1 时不能合
    #[test]
    fn sign_and_unsigned_bound() {
        let f = |k: i64, bound: &str, sign: &str, join: &str| {
            alloc::format!(
                r#"llvm.func @f(%x: i32) -> i1 {{
  %k = llvm.mlir.constant({k} : i32) : i32
  %c31 = llvm.mlir.constant(31 : i32) : i32
  %z = llvm.mlir.constant(0 : i32) : i32
  %a = llvm.icmp "{bound}" %x, %k : i32
  %s = llvm.lshr %x, %c31 : i32
  %b = llvm.icmp "{sign}" %s, %z : i32
  %r = llvm.{join} %a, %b : i1
  llvm.return %r : i1
}}
"#
            )
        };
        let or = run(&f(0x3fda_827a, "ult", "ne", "or"));
        assert!(or.contains(r#"llvm.icmp "slt" %arg0"#) && !or.contains("llvm.or") && !or.contains("llvm.lshr"), "{or}");
        let and = run(&f(0x3fda_827a, "uge", "eq", "and"));
        assert!(and.contains(r#"llvm.icmp "sge" %arg0"#) || and.contains(r#"llvm.icmp "sgt" %arg0"#), "{and}");
        assert!(!and.contains("llvm.and") && !and.contains("llvm.lshr"), "{and}");
        let high = run(&f(-5, "ult", "ne", "or"));
        assert!(high.contains("llvm.or"), "{high}");
    }

    /// xxh64 的形状：进来的边有 `len >=u 32`、回边有 `!(rem - 32 <u 32)`，头里 `rem <u 32` 恒假；进来的边没有守卫时不折
    #[test]
    fn block_arg_range_from_edges() {
        let f = |guard: &str| {
            alloc::format!(
                r#"llvm.func @p()
llvm.func @f(%len: i64) -> i64 {{
  %c32 = llvm.mlir.constant(32 : i64) : i64
  %m32 = llvm.mlir.constant(-32 : i64) : i64
  {guard}
^bb1:
  llvm.br ^bb2(%len : i64)
^bb2(%rem: i64):
  %bad = llvm.icmp "ult" %rem, %c32 : i64
  llvm.cond_br %bad, ^bb5, ^bb3
^bb3:
  %n = llvm.add %rem, %m32 : i64
  %done = llvm.icmp "ult" %n, %c32 : i64
  llvm.cond_br %done, ^bb4(%n : i64), ^bb2(%n : i64)
^bb4(%r: i64):
  llvm.return %r : i64
^bb5:
  llvm.call @p() : () -> ()
  llvm.unreachable
}}
"#
            )
        };
        let got = run(&f(r#"%g = llvm.icmp "uge" %len, %c32 : i64
  llvm.cond_br %g, ^bb1, ^bb4(%len : i64)"#));
        assert!(!got.contains("llvm.call @p"), "越界检查折掉：{got}");
        let got = run(&f("llvm.br ^bb1"));
        assert!(got.contains("llvm.call @p"), "进来的边没守卫不折：{got}");
    }

    /// 整数常量 bitcast 成 f64 / f32：直接成浮点常量（scalbn 的 0x1p1023，规范写法为十进制）；向量的不折
    #[test]
    fn bitcast_int_const_to_float() {
        let src = r#"llvm.func @f(%x: f64, %y: f32) -> f64 {
  %c = llvm.mlir.constant(9214364837600034816 : i64) : i64
  %k = llvm.bitcast %c : i64 to f64
  %m = llvm.fmul %x, %k : f64
  %d = llvm.mlir.constant(-1 : i32) : i32
  %e = llvm.bitcast %d : i32 to f32
  %n = llvm.fadd %y, %e : f32
  %w = llvm.fpext %n : f32 to f64
  %r = llvm.fadd %m, %w : f64
  llvm.return %r : f64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.bitcast"), "{got}");
        // 浮点常量按 MLIR 规则规范打印：能往返的写十进制（2^1023），NaN 照旧写位型
        assert!(got.contains("8.9884656743115795E+307 : f64") && got.contains("0xFFFFFFFF : f32"), "{got}");
    }

    /// bsearch 查找结尾：`zext (a < b) == zext (a > b)` 就是 `a == b`（ne 同理、有符号同理，两边次序任意）
    #[test]
    fn zext_lt_eq_zext_gt() {
        let eq = r#"llvm.func @f(%a: i64, %b: i64) -> i1 {
  %g = llvm.icmp "ugt" %a, %b : i64
  %l = llvm.icmp "ult" %a, %b : i64
  %zg = llvm.zext %g : i1 to i8
  %zl = llvm.zext %l : i1 to i8
  %e = llvm.icmp "eq" %zl, %zg : i8
  llvm.return %e : i1
}
"#;
        let got = run(eq);
        assert!(!got.contains("llvm.zext") && got.contains("llvm.icmp \"eq\" %arg0, %arg1"), "{got}");
        let ne = r#"llvm.func @f(%a: i64, %b: i64) -> i1 {
  %g = llvm.icmp "sgt" %b, %a : i64
  %l = llvm.icmp "sgt" %a, %b : i64
  %zg = llvm.zext %g : i1 to i8
  %zl = llvm.zext %l : i1 to i8
  %n = llvm.icmp "ne" %zg, %zl : i8
  llvm.return %n : i1
}
"#;
        let got = run(ne);
        assert!(!got.contains("llvm.zext") && got.contains("llvm.icmp \"ne\" %arg0, %arg1"), "{got}");
    }

    /// 切片 iter_mut 走栈上数组：游标从 alloca 起每圈 inbounds +4（块参数），到头时 select 出 null；
    /// 判空就是到头的条件本身（游标一定非空）
    #[test]
    fn select_null_on_nonnull_cursor() {
        let src = r#"llvm.func @f() -> i64 {
  %n = llvm.mlir.constant(64 : i64) : i64
  %z = llvm.mlir.constant(0 : i64) : i64
  %one = llvm.mlir.constant(1 : i64) : i64
  %a = llvm.alloca %n x i8 : (i64) -> !llvm.ptr
  %e = llvm.getelementptr inbounds %a[64] : (!llvm.ptr) -> !llvm.ptr, i8
  %null = llvm.mlir.zero : !llvm.ptr
  llvm.br ^bb1(%a, %z : !llvm.ptr, i64)
^bb1(%p: !llvm.ptr, %k: i64):
  %end = llvm.icmp "eq" %p, %e : !llvm.ptr
  %q = llvm.getelementptr inbounds %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %cur = llvm.select %end, %null, %p : i1, !llvm.ptr
  %next = llvm.select %end, %p, %q : i1, !llvm.ptr
  %ci = llvm.ptrtoint %cur : !llvm.ptr to i64
  %none = llvm.icmp "ule" %ci, %z : i64
  llvm.cond_br %none, ^bb2, ^bb3
^bb3:
  %k1 = llvm.add %k, %one : i64
  llvm.br ^bb1(%next, %k1 : !llvm.ptr, i64)
^bb2:
  llvm.return %k : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.ptrtoint"), "判空换成到头的比较：{got}");
    }

    /// `Vec::push` 的 `cap - len < 1` → `cap == len`；常量不是 1 时不动
    #[test]
    fn sub_less_than_one() {
        let f = |k: u32| format!("llvm.func @f(%c: i64, %l: i64) -> i1 {{\n  %k = llvm.mlir.constant({k} : i64) : i64\n  %d = llvm.sub %c, %l : i64\n  %r = llvm.icmp \"ult\" %d, %k : i64\n  llvm.return %r : i1\n}}\n");
        let got = run(&f(1));
        assert!(!got.contains("llvm.sub") && got.contains("llvm.icmp \"eq\""), "{got}");
        let got = run(&f(2));
        assert!(got.contains("llvm.sub") && got.contains("llvm.icmp \"ult\""), "{got}");
    }

    /// 切片的 `end - start`：`(p + n·32) - p` 就是 `n << 5`，再除以元素大小就是 `n`；gep 没有 `nuw` 时左移可能丢位，右移留着；
    /// 两个指针基址不同时不动
    #[test]
    fn pointer_difference() {
        let f = |flags: &str, q: &str| {
            format!(
                "llvm.func @f(%p: !llvm.ptr, %q: !llvm.ptr, %n: i64) -> i64 {{\n  %five = llvm.mlir.constant(5 : i64) : i64\n  %e = llvm.getelementptr {flags} %p[%n] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<32 x i8>\n  %a = llvm.ptrtoint %e : !llvm.ptr to i64\n  %b = llvm.ptrtoint {q} : !llvm.ptr to i64\n  %d = llvm.sub %a, %b : i64\n  %r = llvm.lshr %d, %five : i64\n  llvm.return %r : i64\n}}\n"
            )
        };
        let got = run(&f("inbounds|nuw", "%p"));
        assert!(got.contains("llvm.return %arg2"), "{got}");
        let got = run(&f("inbounds", "%p"));
        assert!(!got.contains("llvm.sub") && got.contains("llvm.lshr"), "{got}");
        let got = run(&f("inbounds|nuw", "%q"));
        assert!(got.contains("llvm.sub"), "{got}");
    }

    /// 读出来的指针带 `dereferenceable` 时非空，判空折成常量；`mayBeNull` 或不带时留着
    #[test]
    fn loaded_pointer_nonnull() {
        let f = |d: &str| format!("llvm.func @f(%s: !llvm.ptr) -> i1 {{\n  %z = llvm.mlir.constant(0 : i64) : i64\n  %p = llvm.load %s {d} : !llvm.ptr -> !llvm.ptr\n  %i = llvm.ptrtoint %p : !llvm.ptr to i64\n  %r = llvm.icmp \"eq\" %i, %z : i64\n  llvm.return %r : i1\n}}\n");
        assert!(!run(&f("dereferenceable<bytes = 0>")).contains("llvm.icmp"));
        assert!(run(&f("dereferenceable<bytes = 8, mayBeNull = true>")).contains("llvm.icmp"));
        assert!(run(&f("")).contains("llvm.icmp"));
    }

    /// chunks(16)：`n = min(len, 16)`（select ult）之后 `n > len` 的越界检查恒假、`n <= 16` 恒真
    #[test]
    fn min_max_compare() {
        let src = r#"llvm.func @f(%len: i64) -> i1 {
  %c16 = llvm.mlir.constant(16 : i64) : i64
  %lt = llvm.icmp "ult" %len, %c16 : i64
  %n = llvm.select %lt, %len, %c16 : i1, i64
  %bad = llvm.icmp "ugt" %n, %len : i64
  %ok = llvm.icmp "ule" %n, %c16 : i64
  %r = llvm.xor %bad, %ok : i1
  llvm.return %r : i1
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.icmp \"ugt\"") && !got.contains("llvm.icmp \"ule\""), "{got}");
    }
}
