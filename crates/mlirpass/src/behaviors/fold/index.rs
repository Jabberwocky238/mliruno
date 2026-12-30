//! index 方言的折叠与常量物化（MLIR `IndexOps.cpp`）。
//!
//! `index` 的位宽由目标决定（32 或 64 位），折叠要两种位宽下都对：
//! - 不检查（`foldBinaryOpUnchecked`）：结果的低 32 位只取决于操作数的低 32 位（加减乘、位运算、左移），按 64 位算。
//! - 检查（`foldBinaryOpChecked`）：64 位、32 位各算一遍，64 位结果截到 32 位与 32 位结果相同才折（除法、取余、
//!   最值、右移）。
//! - 常量物化：`i1` 的布尔值做成 `index.bool.constant`，`index` 类型的整数做成 `index.constant`。

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{ApInt, Const, Scalar};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::index::{self, IndexCmpPredicate};

use super::arith::{attr, def, konst, value};
use super::{Fold,  Folded, Materialize};

/// 内部按 64 位存的 index 值
const WIDTH: u32 = 64;

/// 第 `i` 个操作数的整数常量（标量）
fn int(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<ApInt> {
    let k = konst(ctx, c, i)?;
    if k.elements {
        return None;
    }
    k.values.first()?.int()
}

/// 第 `i` 个操作数的 index 常量（64 位）
fn idx(ctx: &Context, c: &[Option<Attr>], i: usize) -> Option<ApInt> {
    let v = int(ctx, c, i)?;
    Some(if v.width == WIDTH { v } else { v.sext(WIDTH).trunc(WIDTH) })
}

/// 结果类型为 `ty` 的整数常量
fn int_attr(ctx: &Context, v: ApInt, ty: Ty) -> Option<Vec<Folded>> {
    attr(ctx, Const {
        ty,
        values: vec![Scalar::Int(v)],
        elements: false})
}

fn index_attr(ctx: &Context, v: ApInt) -> Option<Vec<Folded>> {
    int_attr(ctx, v, Ty::INDEX)
}

/// `foldBinaryOpUnchecked`：按 64 位算
fn unchecked(ctx: &Context, c: &[Option<Attr>], f: impl Fn(ApInt, ApInt) -> Option<ApInt>) -> Option<Vec<Folded>> {
    index_attr(ctx, f(idx(ctx, c, 0)?, idx(ctx, c, 1)?)?)
}

/// `foldBinaryOpChecked`：64 位、32 位都算，截断后相同才折
fn checked(ctx: &Context, c: &[Option<Attr>], f: impl Fn(ApInt, ApInt) -> Option<ApInt>) -> Option<Vec<Folded>> {
    let (a, b) = (idx(ctx, c, 0)?, idx(ctx, c, 1)?);
    let r64 = f(a, b)?;
    let r32 = f(a.trunc(32), b.trunc(32))?;
    (r64.trunc(32) == r32).then_some(())?;
    index_attr(ctx, r64)
}

/// 宽 `w` 的整数 `n`
fn n(w: u32, n: i128) -> ApInt {
    ApInt::new(w, n)
}

/// `n` 为正（有符号）
fn positive(x: ApInt) -> bool {
    x.scmp(n(x.width, 0)) == Ordering::Greater
}

/// `ceildivs(n, m)`：`m > 0 ? -1 : 1` 记为 `x`，同号时 `(n + x) / m + 1`，异号时 `-(-n / m)`
fn ceil_div_s(a: ApInt, m: ApInt) -> Option<ApInt> {
    if m.is_zero() {
        return None;
    }
    if a.is_zero() {
        return Some(a);
    }
    let m_pos = positive(m);
    if positive(a) != m_pos {
        return Some(a.neg().sdiv(m)?.neg());
    }
    let x = n(a.width, if m_pos { -1 } else { 1 });
    Some(a.add(x).sdiv(m)?.add(n(a.width, 1)))
}

/// `ceildivu(n, m)`：`n == 0 ? 0 : (n - 1) / m + 1`
fn ceil_div_u(a: ApInt, m: ApInt) -> Option<ApInt> {
    if m.is_zero() {
        return None;
    }
    if a.is_zero() {
        return Some(a);
    }
    Some(a.sub(n(a.width, 1)).udiv(m)?.add(n(a.width, 1)))
}

/// `floordivs(n, m)`：`m < 0 ? 1 : -1` 记为 `x`，同号时 `n / m`，异号时 `-1 - (x - n) / m`
fn floor_div_s(a: ApInt, m: ApInt) -> Option<ApInt> {
    if m.is_zero() {
        return None;
    }
    if a.is_zero() {
        return Some(a);
    }
    let m_neg = m.is_negative();
    if a.is_negative() == m_neg {
        return a.sdiv(m);
    }
    let x = n(a.width, if m_neg { 1 } else { -1 });
    Some(n(a.width, -1).sub(x.sub(a).sdiv(m)?))
}

/// 移位量（无符号）小于 32 时的值
fn shift_amount(b: ApInt) -> Option<u32> {
    (b.unsigned() < 32).then(|| b.unsigned() as u32)
}

impl<'a> Fold<'a> for index::ConstantOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Fold<'a> for index::BoolConstantOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Fold<'a> for index::AddOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unchecked(ctx, c, |a, b| Some(a.add(b))).or_else(|| idx(ctx, c, 1).filter(|b| b.is_zero()).and_then(|_| value(self.lhs)))
    }
}

impl<'a> Fold<'a> for index::SubOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unchecked(ctx, c, |a, b| Some(a.sub(b))).or_else(|| idx(ctx, c, 1).filter(|b| b.is_zero()).and_then(|_| value(self.lhs)))
    }
}

impl<'a> Fold<'a> for index::MulOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if let Some(r) = unchecked(ctx, c, |a, b| Some(a.mul(b))) {
            return Some(r);
        }
        let b = idx(ctx, c, 1)?;
        if b.is_one() {
            return value(self.lhs);
        }
        if b.is_zero() {
            return Some(vec![Folded::Attr(c[1]?)]);
        }
        None
    }
}

impl<'a> Fold<'a> for index::DivSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| if b.is_zero() { None } else { a.sdiv(b) })
    }
}

impl<'a> Fold<'a> for index::DivUOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| if b.is_zero() { None } else { a.udiv(b) })
    }
}

impl<'a> Fold<'a> for index::CeilDivSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, ceil_div_s)
    }
}

impl<'a> Fold<'a> for index::CeilDivUOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, ceil_div_u)
    }
}

impl<'a> Fold<'a> for index::FloorDivSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, floor_div_s)
    }
}

impl<'a> Fold<'a> for index::RemSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| if b.is_zero() { None } else { a.srem(b) })
    }
}

impl<'a> Fold<'a> for index::RemUOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| if b.is_zero() { None } else { a.urem(b) })
    }
}

impl<'a> Fold<'a> for index::MaxSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| Some(if a.scmp(b) == Ordering::Greater { a } else { b }))
    }
}

impl<'a> Fold<'a> for index::MaxUOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| Some(if a.ucmp(b) == Ordering::Greater { a } else { b }))
    }
}

impl<'a> Fold<'a> for index::MinSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| Some(if a.scmp(b) == Ordering::Less { a } else { b }))
    }
}

impl<'a> Fold<'a> for index::MinUOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| Some(if a.ucmp(b) == Ordering::Less { a } else { b }))
    }
}

impl<'a> Fold<'a> for index::ShlOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unchecked(ctx, c, |a, b| Some(a.shl(shift_amount(b)?)))
    }
}

impl<'a> Fold<'a> for index::ShrSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| Some(a.ashr(shift_amount(b)?)))
    }
}

impl<'a> Fold<'a> for index::ShrUOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        checked(ctx, c, |a, b| Some(a.lshr(shift_amount(b)?)))
    }
}

impl<'a> Fold<'a> for index::AndOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unchecked(ctx, c, |a, b| Some(a.and(b)))
    }
}

impl<'a> Fold<'a> for index::OrOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unchecked(ctx, c, |a, b| Some(a.or(b)))
    }
}

impl<'a> Fold<'a> for index::XOrOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        unchecked(ctx, c, |a, b| Some(a.xor(b)))
    }
}

/// 变宽到 `w`：`ext` 扩展，不变宽时截断
fn ext_or_trunc(v: ApInt, w: u32, signed: bool) -> ApInt {
    match v.width.cmp(&w) {
        Ordering::Less if signed => v.sext(w),
        Ordering::Less => v.zext(w),
        _ => v.trunc(w)}
}

fn ext(v: ApInt, w: u32, signed: bool) -> ApInt {
    if signed { v.sext(w) } else { v.zext(w) }
}

/// `foldCastOp`：转成 index 时按 64 位目标算；从 index 转出时要求按 32 位目标算也得到同样的结果
fn fold_cast(ctx: &Context, c: &[Option<Attr>], out: Ty, signed: bool) -> Option<Vec<Folded>> {
    let v = int(ctx, c, 0)?;
    if matches!(out, Ty::INDEX) {
        return index_attr(ctx, ext_or_trunc(v, WIDTH, signed));
    }
    let TypeData::Integer { width, .. } = ctx.ty_data(out) else { return None };
    let w = width;
    let r = if w <= &32 {
        v.trunc(*w)
    } else if w >= &64 {
        if ext(v.trunc(32), 64, signed) != v {
            return None;
        }
        ext(v, *w, signed)
    } else {
        let r = v.trunc(*w);
        if r != ext(v.trunc(32), *w, signed) {
            return None;
        }
        r
    };
    int_attr(ctx, r, out.clone())
}

impl<'a> Fold<'a> for index::CastSOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        fold_cast(ctx, c, self.output, true)
    }
}

impl<'a> Fold<'a> for index::CastUOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        fold_cast(ctx, c, self.output, false)
    }
}

/// 按谓词比较两个整数
fn compare(p: IndexCmpPredicate, a: ApInt, b: ApInt) -> bool {
    use IndexCmpPredicate::*;
    let (s, u) = (a.scmp(b), a.ucmp(b));
    match p {
        eq => a == b,
        ne => a != b,
        slt => s == Ordering::Less,
        sle => s != Ordering::Greater,
        sgt => s == Ordering::Greater,
        sge => s != Ordering::Less,
        ult => u == Ordering::Less,
        ule => u != Ordering::Greater,
        ugt => u == Ordering::Greater,
        uge => u != Ordering::Less}
}

/// 整数区间：有符号、无符号两种解释的上下界（MLIR `ConstantIntRanges`）
#[derive(Clone, Copy)]
struct Range {
    umin: ApInt,
    umax: ApInt,
    smin: ApInt,
    smax: ApInt}

impl Range {
    fn constant(v: ApInt) -> Self {
        Self { umin: v, umax: v, smin: v, smax: v }
    }

    /// 有符号区间；跨过正负分界时无符号解释是全集
    fn signed(smin: ApInt, smax: ApInt) -> Self {
        let w = smin.width;
        let (umin, umax) = if smin.is_negative() == smax.is_negative() { (smin, smax) } else { (ApInt::zero(w), ApInt::all_ones(w)) };
        Self { umin, umax, smin, smax }
    }

    /// 无符号区间；跨过有符号最大值时有符号解释是全集
    fn unsigned(umin: ApInt, umax: ApInt) -> Self {
        let w = umin.width;
        let (smin, smax) = if umin.is_negative() == umax.is_negative() { (umin, umax) } else { (ApInt::signed_min(w), ApInt::signed_max(w)) };
        Self { umin, umax, smin, smax }
    }

    fn constant_value(&self) -> Option<ApInt> {
        if self.umin == self.umax {
            Some(self.umin)
        } else if self.smin == self.smax {
            Some(self.smin)
        } else {
            None
        }
    }
}

/// 区间 `l` 与 `r` 一定满足谓词 `p`（MLIR `intrange` 的 `isStaticallyTrue`）
fn statically_true(p: IndexCmpPredicate, l: Range, r: Range) -> bool {
    use IndexCmpPredicate::*;
    match p {
        sle => l.smax.scmp(r.smin) != Ordering::Greater,
        slt => l.smax.scmp(r.smin) == Ordering::Less,
        ule => l.umax.ucmp(r.umin) != Ordering::Greater,
        ult => l.umax.ucmp(r.umin) == Ordering::Less,
        sge => l.smin.scmp(r.smax) != Ordering::Less,
        sgt => l.smin.scmp(r.smax) == Ordering::Greater,
        uge => l.umin.ucmp(r.umax) != Ordering::Less,
        ugt => l.umin.ucmp(r.umax) == Ordering::Greater,
        eq => matches!((l.constant_value(), r.constant_value()), (Some(a), Some(b)) if a == b),
        ne => {
            let sne = statically_true(slt, l, r) || statically_true(sgt, l, r);
            let une = statically_true(ult, l, r) || statically_true(ugt, l, r);
            sne && une
        }
    }
}

fn invert(p: IndexCmpPredicate) -> IndexCmpPredicate {
    use IndexCmpPredicate::*;
    match p {
        eq => ne,
        ne => eq,
        slt => sge,
        sge => slt,
        sle => sgt,
        sgt => sle,
        ult => uge,
        uge => ult,
        ule => ugt,
        ugt => ule}
}

/// `intrange::evaluatePred`
fn evaluate(p: IndexCmpPredicate, l: Range, r: Range) -> Option<bool> {
    if statically_true(p, l, r) {
        Some(true)
    } else if statically_true(invert(p), l, r) {
        Some(false)
    } else {
        None
    }
}

/// 左边是 `min/max(x, cstA)` 时它的取值区间（宽 `w`）
#[derive(Clone, Copy)]
enum Bounded {
    MinS,
    MinU,
    MaxS,
    MaxU}

fn bounded_range(kind: Bounded, a: ApInt) -> Range {
    let w = a.width;
    match kind {
        Bounded::MinS => Range::signed(ApInt::signed_min(w), a),
        Bounded::MinU => Range::unsigned(ApInt::zero(w), a),
        Bounded::MaxS => Range::signed(a, ApInt::signed_max(w)),
        Bounded::MaxU => Range::unsigned(a, ApInt::all_ones(w))}
}

/// `v` 由 `index.minsi/minu/maxs/maxu` 定义且右操作数是 `index.constant` 时：种类与常量
fn min_max_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(Bounded, ApInt)> {
    let ctx = ssa.ctx();
    let (kind, rhs) = if let Some(o) = def::<index::MinSOp>(ssa, v) {
        (Bounded::MinS, o.rhs)
    } else if let Some(o) = def::<index::MinUOp>(ssa, v) {
        (Bounded::MinU, o.rhs)
    } else if let Some(o) = def::<index::MaxSOp>(ssa, v) {
        (Bounded::MaxS, o.rhs)
    } else if let Some(o) = def::<index::MaxUOp>(ssa, v) {
        (Bounded::MaxU, o.rhs)
    } else {
        return None;
    };
    let k = def::<index::ConstantOp>(ssa, rhs)?;
    let a = Const::of(ctx, k.value)?.values.first()?.int()?;
    Some((kind, if a.width == WIDTH { a } else { a.sext(WIDTH).trunc(WIDTH) }))
}

impl<'a> Fold<'a> for index::CmpOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let b = idx(ctx, c, 1);
        if let (Some(a), Some(b)) = (idx(ctx, c, 0), b) {
            let r64 = compare(self.pred, a, b);
            if r64 == compare(self.pred, a.trunc(32), b.trunc(32)) {
                return Some(vec![Folded::Attr(ctx.attr(AttrData::Bool(r64)))]);
            }
        }
        // cmp(max/min(x, cstA), cstB)
        if let (Some((kind, a)), Some(b)) = (min_max_of(ssa, self.lhs), b) {
            let r64 = evaluate(self.pred, bounded_range(kind, a), Range::constant(b));
            let r32 = evaluate(self.pred, bounded_range(kind, a.trunc(32)), Range::constant(b.trunc(32)));
            if let (Some(x), Some(y)) = (r64, r32)
                && x == y
            {
                return Some(vec![Folded::Attr(ctx.attr(AttrData::Bool(x)))]);
            }
        }
        if self.lhs == self.rhs {
            use IndexCmpPredicate::*;
            return Some(vec![Folded::Attr(ctx.attr(AttrData::Bool(matches!(self.pred, eq | sge | sle | uge | ule))))]);
        }
        None
    }
}

impl<'a> Materialize<'a> for index::BoolConstantOp {
    /// 只物化 `i1` 的布尔值
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        let ty = h;
        let AttrData::Bool(_) = ctx.attr_data(value) else { return None };
        if !matches!(ctx.ty_data(ty), TypeData::Integer { width: 1, .. }) {
            return None;
        }
        Some(Self {
            value: value.clone(),
            result: h,
            ..Default::default()
        })
    }
}

impl<'a> Materialize<'a> for index::ConstantOp {
    /// 只物化 `index` 类型的整数
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        let ty = h;
        if !matches!(ctx.attr_data(value), AttrData::Int { ty: Some(Ty::INDEX), .. } | AttrData::WideInt { ty: Some(Ty::INDEX), .. }) || !matches!(ty, Ty::INDEX) {
            return None;
        }
        Some(Self {
            value: value.clone(),
            result: h,
            ..Default::default()
        })
    }
}
