//! complex 方言的折叠与常量物化（MLIR `ComplexOps.cpp`）：`complex.constant` 的值是 `[实部, 虚部]` 两个元素的数组。

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::complex;

use alloc::vec;
use alloc::vec::Vec;

use crate::Behaviors;
use super::{Fold, Folded, Materialize, has_flags, value};

/// complex 方言的折叠
pub(super) fn register(b: &mut Behaviors) {
    b.op::<complex::BitcastOp>().fold();
    b.op::<complex::CreateOp>().fold();
    b.op::<complex::AddOp>().fold();
    b.op::<complex::SubOp>().fold();
    b.op::<complex::MulOp>().fold();
    b.op::<complex::DivOp>().fold();
    b.op::<complex::ConstantOp>().fold_with(|o, _, _| Some(vec![Folded::Attr(o.value)]));
    b.op::<complex::ReOp>().fold_with(|o, ssa, c| component(ssa, c, o.complex, 0));
    b.op::<complex::ImOp>().fold_with(|o, ssa, c| component(ssa, c, o.complex, 1));
    // neg(neg(a)) → a
    b.op::<complex::NegOp>().fold_with(|o, ssa, _| value(ssa.value(o.complex).defining::<complex::NegOp>()?.complex));
    // log(exp(a)) → a
    b.op::<complex::LogOp>().fold_with(|o, ssa, _| value(ssa.value(o.complex).defining::<complex::ExpOp>()?.complex));
    // exp(log(a)) → a
    b.op::<complex::ExpOp>().fold_with(|o, ssa, _| value(ssa.value(o.complex).defining::<complex::LogOp>()?.complex));
    // conj(conj(a)) → a
    b.op::<complex::ConjOp>().fold_with(|o, ssa, _| value(ssa.value(o.complex).defining::<complex::ConjOp>()?.complex));
}

/// 复数常量 `[实部, 虚部]` 的两个属性
fn parts(ctx: &Context, a: Option<Attr>) -> Option<&[Attr]> {
    match ctx.attr_data(a?) {
        AttrData::Array(xs) if xs.len() == 2 => Some(xs),
        _ => None}
}

/// 复数一部分的类型：不带类型的浮点字面量是 f64
fn part_type(ctx: &Context, a: Attr) -> Option<Ty> {
    match ctx.attr_data(a) {
        AttrData::Float { ty: None, .. } => Some(Ty::F64),
        a => a.own_type()}
}

/// 浮点常量的值（只用来判 0 / 1 / NaN）：按部件类型读；f80 / f128 经宽浮点读近似值
fn float(ctx: &Context, a: Attr) -> Option<f64> {
    if !matches!(ctx.attr_data(a), AttrData::Float { .. } | AttrData::Int { .. } | AttrData::WideInt { .. }) {
        return None;
    }
    if let Some(f) = mlirformat::ApFloat::of_attr(ctx, a, part_type(ctx, a)?) {
        return Some(f.to_f64());
    }
    match mlirformat::Const::of(ctx, a)?.values.first()? {
        mlirformat::Scalar::Wide(w) => Some(w.value),
        _ => None,
    }
}

/// 复数常量的 (实部, 虚部)
fn floats(ctx: &Context, a: Option<Attr>) -> Option<(f64, f64)> {
    let xs = parts(ctx, a)?;
    Some((float(ctx, xs[0])?, float(ctx, xs[1])?))
}

/// `v` 由 `complex.constant` 定义时的 (实部, 虚部)
fn constant_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(f64, f64)> {
    let ctx = ssa.ctx();
    floats(ctx, Some(ssa.value(v).defining::<complex::ConstantOp>()?.value))
}

impl<'a> Materialize<'a> for complex::ConstantOp {
    /// `isBuildableWith`：类型是 complex，值是两个元素的数组，元素类型都是 complex 的元素类型
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        let ty = h;
        let TypeData::Complex(elem) = ctx.ty_data(ty) else { return None };
        let AttrData::Array(parts) = ctx.attr_data(value) else { return None };
        let elem = *elem;
        (parts.len() == 2 && parts.iter().all(|p| part_type(ctx, *p).as_ref() == Some(&elem))).then(|| Self {
            value,
            complex: h,
            ..Default::default()
        })
    }
}

impl<'a> Fold<'a> for complex::BitcastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        (ssa.value(self.operand).ty() == self.result).then_some(())?;
        value(self.operand)
    }
}

impl<'a> Fold<'a> for complex::CreateOp {
    /// create(re(x), im(x)) → x
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (re, im) = (ssa.value(self.real).defining::<complex::ReOp>()?, ssa.value(self.imaginary).defining::<complex::ImOp>()?);
        (re.complex == im.complex).then_some(())?;
        value(re.complex)
    }
}

/// re / im：常量取对应的部分；create(a, b) 取对应的操作数
fn component(ssa: &StaticSingleAssignment<'_>, c: &[Option<Attr>], v: ValueId, i: usize) -> Option<Vec<Folded>> {
    let ctx = ssa.ctx();
    if let Some(xs) = parts(ctx, *c.first()?) {
        return Some(vec![Folded::Attr(xs[i])]);
    }
    let create = ssa.value(v).defining::<complex::CreateOp>()?;
    value(if i == 0 { create.real } else { create.imaginary })
}

/// `v` 是 `complex.constant<0.0, 0.0>`
fn is_zero_constant(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    constant_of(ssa, v).is_some_and(|(re, im)| re == 0.0 && im == 0.0)
}

impl<'a> Fold<'a> for complex::AddOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        // add(sub(a, b), b) → a；add(b, sub(a, b)) → a
        if let Some(sub) = ssa.value(self.lhs).defining::<complex::SubOp>()
            && sub.rhs == self.rhs
        {
            return value(sub.lhs);
        }
        if let Some(sub) = ssa.value(self.rhs).defining::<complex::SubOp>()
            && sub.rhs == self.lhs
        {
            return value(sub.lhs);
        }
        // add(a, 0) → a
        is_zero_constant(ssa, self.rhs).then_some(())?;
        value(self.lhs)
    }
}

impl<'a> Fold<'a> for complex::SubOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        // sub(add(a, b), b) → a
        if let Some(add) = ssa.value(self.lhs).defining::<complex::AddOp>()
            && add.rhs == self.rhs
        {
            return value(add.lhs);
        }
        // sub(a, 0) → a
        is_zero_constant(ssa, self.rhs).then_some(())?;
        value(self.lhs)
    }
}

impl<'a> Fold<'a> for complex::MulOp {
    /// mul(a, <1.0, 0.0>) → a
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let (re, im) = constant_of(ssa, self.rhs)?;
        (im == 0.0 && re == 1.0).then_some(())?;
        value(self.lhs)
    }
}

impl<'a> Fold<'a> for complex::DivOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        // 左边是含 NaN 的常量 → <NaN, NaN>（用左边那个 NaN 部分）
        let lhs = floats(ctx, *c.first()?);
        if let Some((re, im)) = lhs
            && (re.is_nan() || im.is_nan())
        {
            let xs = parts(ctx, c[0])?;
            let nan = xs[if re.is_nan() { 0 } else { 1 }];
            return Some(vec![Folded::Attr(ctx.attr(AttrData::Array((vec![nan, nan]).into())))]);
        }
        // div(a, <1.0, 0.0>) → a：a 是（不含 NaN 的）常量，或带 nnan
        let (re, im) = floats(ctx, *c.get(1)?)?;
        (im == 0.0 && re == 1.0).then_some(())?;
        (lhs.is_some() || has_flags(self.fastmath, mlirformat::dialects::arith::FastMathFlags::nnan)).then_some(())?;
        value(self.lhs)
    }
}

