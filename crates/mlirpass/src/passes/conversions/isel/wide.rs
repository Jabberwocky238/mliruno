//! `i128` 的选指令规则：值放在一对 64 位寄存器里（低半、高半），同 LLVM 类型合法化的 `ExpandInteger`。不是 pass。
//!
//! - 加减：低半运算后比较求进位 / 借位（比较 + 置位），加进 / 减出高半；与、或、异或按半做；
//!   乘：低半之积的高 64 位（`mulhu`）加上两个交叉积。
//! - 移位：常量移位量直接拼；变量移位量（只看低半的低 7 位）先按"< 64"拼，再按第 6 位条件选择"≥ 64"的结果。
//! - 比较：相等看两半异或的或；大小看高半，高半相等时看低半（无符号），条件选择。
//! - 扩展、截断、常量、`select`、取数存数按半做；`ctlz` / `cttz` 两半各算再选；`bswap` / `bitreverse` 两半各翻再交换
//!   （目标有翻转指令时）；除法、取余、与浮点互转调 compiler-rt / libgcc（`__divti3` / `__floattidf` …）。
//! - 整数规则（各目标的 `int.rs`）遇到 `i128` 不匹配，同一个根接着试这里的。

use alloc::string::String;

use mlircontext::{FloatKind, OpId, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::super::Cast;
use super::{Isel, IselTarget, R, Ret, is_wide};
use crate::{Rewriter, Rule, RuleTable};

/// 结果是不是 `i128`
fn wide_result(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    is_wide(rw.ssa().value(rw.ssa().op(op).result(0)).ty())
}

/// 用一对值替换 `op` 的结果
fn done(rw: &mut Rewriter<'_, '_>, op: OpId, lo: ValueId, hi: ValueId) -> bool {
    Cast::replace_many(rw, op, &[lo, hi]);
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
fn add_sub<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, a: ValueId, b: ValueId, sub: bool) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = T::emit(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let lo_cc = cc(&e).2;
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
    done(e.rw(), op, lo, hi)
}

/// 规则的种类（`R<T, K>` 的 `K`）
mod kind {
    pub(super) struct Add;
    pub(super) struct Sub;
    pub(super) struct Mul;
    pub(super) struct And;
    pub(super) struct Or;
    pub(super) struct Xor;
    pub(super) struct Shl;
    pub(super) struct LShr;
    pub(super) struct AShr;
    pub(super) struct SDiv;
    pub(super) struct UDiv;
    pub(super) struct SRem;
    pub(super) struct URem;
    pub(super) struct ICmp;
    pub(super) struct Select;
    pub(super) struct ZExt;
    pub(super) struct SExt;
    pub(super) struct Trunc;
    pub(super) struct Constant;
    pub(super) struct Zero;
    pub(super) struct Poison;
    pub(super) struct Undef;
    pub(super) struct Load;
    pub(super) struct Store;
    pub(super) struct Ctlz;
    pub(super) struct Cttz;
    pub(super) struct Bswap;
    pub(super) struct Bitreverse;
    pub(super) struct SIToFP;
    pub(super) struct UIToFP;
    pub(super) struct FPToSI;
    pub(super) struct FPToUI;
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Add> {
    type Root = llvm::AddOp;

    fn rewrite(&self, r: &llvm::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        add_sub::<T>(rw, op, r.lhs, r.rhs, false)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Sub> {
    type Root = llvm::SubOp;

    fn rewrite(&self, r: &llvm::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        add_sub::<T>(rw, op, r.lhs, r.rhs, true)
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

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Mul> {
    type Root = llvm::MulOp;

    fn rewrite(&self, r: &llvm::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !wide_result(rw, op) {
            return false;
        }
        // 高半已知为 0 的（`zext` 自不宽于 64 位、高半为 0 的常量）不用算交叉积：u64 × u64 → u128 只要 `mul` + `umulh`
        let (za, zb) = (hi_zero(rw, r.lhs), hi_zero(rw, r.rhs));
        let mut e = T::emit(rw, op);
        let Some(((a0, a1), (b0, b1))) = operands(&mut e, r.lhs, r.rhs) else { return false };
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
        done(e.rw(), op, lo, hi)
    }
}

/// 按位运算
#[derive(Clone, Copy)]
enum Bit {
    And,
    Or,
    Xor,
}

fn bitwise<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Bit, a: ValueId, b: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = T::emit(rw, op);
    let Some(((a0, a1), (b0, b1))) = operands(&mut e, a, b) else { return false };
    let mut f = |x, y| match k {
        Bit::And => e.and(x, y),
        Bit::Or => e.or(x, y),
        Bit::Xor => e.xor(x, y),
    };
    let lo = f(a0, b0);
    let hi = f(a1, b1);
    done(e.rw(), op, lo, hi)
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::And> {
    type Root = llvm::AndOp;

    fn rewrite(&self, r: &llvm::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise::<T>(rw, op, Bit::And, r.lhs, r.rhs)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Or> {
    type Root = llvm::OrOp;

    fn rewrite(&self, r: &llvm::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise::<T>(rw, op, Bit::Or, r.lhs, r.rhs)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Xor> {
    type Root = llvm::XOrOp;

    fn rewrite(&self, r: &llvm::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise::<T>(rw, op, Bit::Xor, r.lhs, r.rhs)
    }
}

/// 移位的种类
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shift {
    Shl,
    LShr,
    AShr,
}

fn shift<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, k: Shift, a: ValueId, amount: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = T::emit(rw, op);
    let Some((a0, a1)) = e.pair(a) else { return false };
    let (lo, hi) = match e.const_wide(amount) {
        Some(n) => shift_const(&mut e, k, a0, a1, (n & 127) as u32),
        None => {
            let Some((s, _)) = e.pair(amount) else { return false };
            shift_var(&mut e, k, a0, a1, s)
        }
    };
    done(e.rw(), op, lo, hi)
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

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Shl> {
    type Root = llvm::ShlOp;

    fn rewrite(&self, r: &llvm::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift::<T>(rw, op, Shift::Shl, r.lhs, r.rhs)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::LShr> {
    type Root = llvm::LShrOp;

    fn rewrite(&self, r: &llvm::LShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift::<T>(rw, op, Shift::LShr, r.lhs, r.rhs)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::AShr> {
    type Root = llvm::AShrOp;

    fn rewrite(&self, r: &llvm::AShrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift::<T>(rw, op, Shift::AShr, r.lhs, r.rhs)
    }
}

/// 调库函数 `name`，结果是 `rets` 类的值；结果是 `i128` 时为一对
fn libcall<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, name: String, args: &[ValueId], rets: &[Ret]) -> bool {
    let mut e = T::emit(rw, op);
    let Some(vals) = e.libcall(name, args, rets) else { return false };
    if vals.len() == 2 {
        Cast::replace_many(e.rw(), op, &vals);
    } else {
        Cast::replace(e.rw(), op, &vals);
    }
    true
}

/// 除法 / 取余：`__{u,}{div,mod}ti3`
fn divide<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, base: &str, a: ValueId, b: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    libcall::<T>(rw, op, alloc::format!("__{base}ti3"), &[a, b], &[Ret::X64, Ret::X64])
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::SDiv> {
    type Root = llvm::SDivOp;

    fn rewrite(&self, r: &llvm::SDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide::<T>(rw, op, "div", r.lhs, r.rhs)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::UDiv> {
    type Root = llvm::UDivOp;

    fn rewrite(&self, r: &llvm::UDivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide::<T>(rw, op, "udiv", r.lhs, r.rhs)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::SRem> {
    type Root = llvm::SRemOp;

    fn rewrite(&self, r: &llvm::SRemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide::<T>(rw, op, "mod", r.lhs, r.rhs)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::URem> {
    type Root = llvm::URemOp;

    fn rewrite(&self, r: &llvm::URemOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        divide::<T>(rw, op, "umod", r.lhs, r.rhs)
    }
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

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::ICmp> {
    type Root = llvm::ICmpOp;

    fn rewrite(&self, r: &llvm::ICmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(rw.ssa().value(r.lhs).ty()) {
            return false;
        }
        let mut e = T::emit(rw, op);
        let Some(v) = compare(&mut e, r.predicate, r.lhs, r.rhs) else { return false };
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

fn select<'s, 'a, E: Isel<'s, 'a>>(e: &mut E, r: &llvm::SelectOp) -> Option<(ValueId, ValueId)> {
    let c = e.get(r.condition)?;
    let ((t0, t1), (f0, f1)) = operands(e, r.true_value, r.false_value)?;
    let f = e.test(c);
    let lo = e.select(f, E::NE, t0, f0);
    let hi = e.select(f, E::NE, t1, f1);
    Some((lo, hi))
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Select> {
    type Root = llvm::SelectOp;

    fn rewrite(&self, r: &llvm::SelectOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(&r.res) {
            return false;
        }
        let mut e = T::emit(rw, op);
        let Some((lo, hi)) = select(&mut e, r) else { return false };
        done(e.rw(), op, lo, hi)
    }
}

/// 扩展到 `i128`（值已按约定符号扩展到 64 位）
fn extend<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let Some(w) = T::width_of(rw.ssa().value(arg).ty()) else { return false };
    let mut e = T::emit(rw, op);
    let Some(x) = e.get(arg) else { return false };
    let (lo, hi) = if signed {
        let lo = if w == 1 { e.neg(x) } else { x };
        let hi = e.ashr(lo, 63);
        (lo, hi)
    } else {
        (e.zext(x, w), e.zero())
    };
    done(e.rw(), op, lo, hi)
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::ZExt> {
    type Root = llvm::ZExtOp;

    fn rewrite(&self, r: &llvm::ZExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        extend::<T>(rw, op, false, r.arg)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::SExt> {
    type Root = llvm::SExtOp;

    fn rewrite(&self, r: &llvm::SExtOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        extend::<T>(rw, op, true, r.arg)
    }
}

/// 从 `i128` 截断：取低半，按约定扩展
impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Trunc> {
    type Root = llvm::TruncOp;

    fn rewrite(&self, r: &llvm::TruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = T::width_of(&r.res) else { return false };
        let mut e = T::emit(rw, op);
        let Some((lo, _)) = e.pair(r.arg) else { return false };
        let v = match w {
            1 => e.and_imm(lo, 1),
            64 => lo,
            _ => e.sext(lo, w),
        };
        Cast::replace(e.rw(), op, &[v]);
        true
    }
}

/// 常量：拆成两半放进寄存器
impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Constant> {
    type Root = llvm::ConstantOp;

    fn rewrite(&self, _: &llvm::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !wide_result(rw, op) {
            return false;
        }
        let v = rw.ssa().op(op).result(0);
        let mut e = T::emit(rw, op);
        let Some((lo, hi)) = e.pair(v) else { return false };
        done(e.rw(), op, lo, hi)
    }
}

/// `poison` / `undef` / `zero`：两半都是 0
fn zero<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = T::emit(rw, op);
    let z = e.zero();
    done(e.rw(), op, z, z)
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Zero> {
    type Root = llvm::ZeroOp;

    fn rewrite(&self, _: &llvm::ZeroOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero::<T>(rw, op)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Poison> {
    type Root = llvm::PoisonOp;

    fn rewrite(&self, _: &llvm::PoisonOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero::<T>(rw, op)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Undef> {
    type Root = llvm::UndefOp;

    fn rewrite(&self, _: &llvm::UndefOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        zero::<T>(rw, op)
    }
}

/// 非原子的
fn plain(o: Option<llvm::AtomicOrdering>) -> bool {
    matches!(o, None | Some(llvm::AtomicOrdering::NotAtomic))
}

/// 取数：两次 64 位读（低半在低地址）
impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Load> {
    type Root = llvm::LoadOp;

    fn rewrite(&self, r: &llvm::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(&r.res) || !plain(r.ordering) {
            return false;
        }
        let mut e = T::emit(rw, op);
        let Some(addr) = e.get(r.addr) else { return false };
        let lo = e.load64(addr, 0);
        let hi = e.load64(addr, 8);
        done(e.rw(), op, lo, hi)
    }
}

/// 存数：两次 64 位写
impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Store> {
    type Root = llvm::StoreOp;

    fn rewrite(&self, r: &llvm::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !is_wide(rw.ssa().value(r.value).ty()) || !plain(r.ordering) {
            return false;
        }
        let mut e = T::emit(rw, op);
        let (Some((lo, hi)), Some(addr)) = (e.pair(r.value), e.get(r.addr)) else { return false };
        e.store64(addr, 0, lo);
        e.store64(addr, 8, hi);
        e.rw().erase(op);
        true
    }
}

/// `ctlz` / `cttz`：两半各算，按高半（`ctlz`）/ 低半（`cttz`）是否为零选
fn count_zeros<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, leading: bool) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = T::emit(rw, op);
    let Some((a0, a1)) = e.pair(x) else { return false };
    let (first, second) = if leading { (a1, a0) } else { (a0, a1) };
    let n1 = if leading { e.clz(first) } else { e.ctz(first) };
    let n2 = if leading { e.clz(second) } else { e.ctz(second) };
    let n2 = e.add_imm(n2, 64);
    let z = e.zero();
    // 比较紧挨着条件选择（x86 的 `bsr` / `bsf`、减法都改标志）
    let f = e.test(first);
    let eq = cc(&e).0;
    let lo = e.select(f, eq, n2, n1);
    done(e.rw(), op, lo, z)
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Ctlz> {
    type Root = llvm::CountLeadingZerosOp;

    fn rewrite(&self, r: &llvm::CountLeadingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        count_zeros::<T>(rw, op, r.in_, true)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Cttz> {
    type Root = llvm::CountTrailingZerosOp;

    fn rewrite(&self, r: &llvm::CountTrailingZerosOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        count_zeros::<T>(rw, op, r.in_, false)
    }
}

/// `bswap` / `bitreverse`：两半各自翻转后交换（目标没有翻转指令时不匹配）
fn reverse<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, bytes: bool) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let mut e = T::emit(rw, op);
    let Some((a0, a1)) = e.pair(x) else { return false };
    let (Some(lo), Some(hi)) = (e.reverse(a1, bytes), e.reverse(a0, bytes)) else { return false };
    done(e.rw(), op, lo, hi)
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Bswap> {
    type Root = llvm::ByteSwapOp;

    fn rewrite(&self, r: &llvm::ByteSwapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse::<T>(rw, op, r.in_, true)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::Bitreverse> {
    type Root = llvm::BitReverseOp;

    fn rewrite(&self, r: &llvm::BitReverseOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        reverse::<T>(rw, op, r.in_, false)
    }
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
fn int_to_fp<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId, res: &Type<'_>) -> bool {
    if !is_wide(rw.ssa().value(arg).ty()) {
        return false;
    }
    let Some((sfx, c)) = float(res) else { return false };
    let un = if signed { "" } else { "un" };
    libcall::<T>(rw, op, alloc::format!("__float{un}ti{sfx}"), &[arg], &[c])
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::SIToFP> {
    type Root = llvm::SIToFPOp;

    fn rewrite(&self, r: &llvm::SIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<T>(rw, op, true, r.arg, &r.res)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::UIToFP> {
    type Root = llvm::UIToFPOp;

    fn rewrite(&self, r: &llvm::UIToFPOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_fp::<T>(rw, op, false, r.arg, &r.res)
    }
}

/// 浮点转 `i128`：`__fix{uns,}{sf,df}ti`
fn fp_to_int<T: IselTarget>(rw: &mut Rewriter<'_, '_>, op: OpId, signed: bool, arg: ValueId) -> bool {
    if !wide_result(rw, op) {
        return false;
    }
    let Some((sfx, _)) = float(rw.ssa().value(arg).ty()) else { return false };
    let uns = if signed { "" } else { "uns" };
    libcall::<T>(rw, op, alloc::format!("__fix{uns}{sfx}ti"), &[arg], &[Ret::X64, Ret::X64])
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::FPToSI> {
    type Root = llvm::FPToSIOp;

    fn rewrite(&self, r: &llvm::FPToSIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<T>(rw, op, true, r.arg)
    }
}

impl<'a, T: IselTarget> Rule<'a> for R<T, kind::FPToUI> {
    type Root = llvm::FPToUIOp;

    fn rewrite(&self, r: &llvm::FPToUIOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        fp_to_int::<T>(rw, op, false, r.arg)
    }
}

/// 登记目标 `T` 的 `i128` 规则
pub(in super::super) fn register<T: IselTarget>(t: &mut RuleTable) {
    use kind::*;
    t.add(R::<T, Add>::new()).add(R::<T, Sub>::new()).add(R::<T, Mul>::new()).add(R::<T, And>::new()).add(R::<T, Or>::new()).add(R::<T, Xor>::new());
    t.add(R::<T, Shl>::new()).add(R::<T, LShr>::new()).add(R::<T, AShr>::new());
    t.add(R::<T, SDiv>::new()).add(R::<T, UDiv>::new()).add(R::<T, SRem>::new()).add(R::<T, URem>::new()).add(R::<T, ICmp>::new()).add(R::<T, Select>::new());
    t.add(R::<T, ZExt>::new()).add(R::<T, SExt>::new()).add(R::<T, Trunc>::new()).add(R::<T, Constant>::new());
    t.add(R::<T, Zero>::new()).add(R::<T, Poison>::new()).add(R::<T, Undef>::new());
    t.add(R::<T, Load>::new()).add(R::<T, Store>::new()).add(R::<T, Ctlz>::new()).add(R::<T, Cttz>::new());
    t.add(R::<T, Bswap>::new()).add(R::<T, Bitreverse>::new());
    t.add(R::<T, SIToFP>::new()).add(R::<T, UIToFP>::new()).add(R::<T, FPToSI>::new()).add(R::<T, FPToUI>::new());
}
