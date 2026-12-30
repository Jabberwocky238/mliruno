//! complex 方言的折叠与常量物化（MLIR `ComplexOps.cpp`）：`complex.constant` 的值是 `[实部, 虚部]` 两个元素的数组。

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::complex;

use alloc::vec;
use alloc::vec::Vec;

use super::{Fold, Folded, Materialize, has_flags};

fn value(v: ValueId) -> Option<Vec<Folded>> {
    Some(vec![Folded::Value(v)])
}

/// `v` 由 op `T` 定义时取出它
fn def<'a, T: Fold<'a>>(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<T> {
    ssa.op(ssa.value(v).defining_op()?).get::<T>()
}

/// 复数常量 `[实部, 虚部]` 的两个属性
fn parts<'c>(ctx: &'c Context, a: Option<Attr>) -> Option<&'c [Attr]> {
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
    floats(ctx, Some(def::<complex::ConstantOp>(ssa, v)?.value))
}

impl<'a> Fold<'a> for complex::ConstantOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for complex::ConstantOp {
    /// `isBuildableWith`：类型是 complex，值是两个元素的数组，元素类型都是 complex 的元素类型
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        let ty = h;
        let TypeData::Complex(elem) = ctx.ty_data(ty) else { return None };
        let AttrData::Array(parts) = ctx.attr_data(value) else { return None };
        let elem = (*elem).clone();
        (parts.len() == 2 && parts.iter().all(|p| part_type(ctx, *p).as_ref() == Some(&elem))).then(|| Self {
            value: value.clone(),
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
        let (re, im) = (def::<complex::ReOp>(ssa, self.real)?, def::<complex::ImOp>(ssa, self.imaginary)?);
        (re.complex == im.complex).then_some(())?;
        value(re.complex)
    }
}

/// re / im：常量取对应的部分；create(a, b) 取对应的操作数
fn component(ssa: &StaticSingleAssignment<'_>, c: &[Option<Attr>], v: ValueId, i: usize) -> Option<Vec<Folded>> {
    let ctx = ssa.ctx();
    if let Some(xs) = parts(ctx, *c.first()?) {
        return Some(vec![Folded::Attr(xs[i].clone())]);
    }
    let create = def::<complex::CreateOp>(ssa, v)?;
    value(if i == 0 { create.real } else { create.imaginary })
}

impl<'a> Fold<'a> for complex::ReOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        component(ssa, c, self.complex, 0)
    }
}

impl<'a> Fold<'a> for complex::ImOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        component(ssa, c, self.complex, 1)
    }
}

/// `v` 是 `complex.constant<0.0, 0.0>`
fn is_zero_constant(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    constant_of(ssa, v).is_some_and(|(re, im)| re == 0.0 && im == 0.0)
}

impl<'a> Fold<'a> for complex::AddOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        // add(sub(a, b), b) → a；add(b, sub(a, b)) → a
        if let Some(sub) = def::<complex::SubOp>(ssa, self.lhs)
            && sub.rhs == self.rhs
        {
            return value(sub.lhs);
        }
        if let Some(sub) = def::<complex::SubOp>(ssa, self.rhs)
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
        if let Some(add) = def::<complex::AddOp>(ssa, self.lhs)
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
            let nan = xs[if re.is_nan() { 0 } else { 1 }].clone();
            return Some(vec![Folded::Attr(ctx.attr(AttrData::Array((vec![nan.clone(), nan]).into())))]);
        }
        // div(a, <1.0, 0.0>) → a：a 是（不含 NaN 的）常量，或带 nnan
        let (re, im) = floats(ctx, *c.get(1)?)?;
        (im == 0.0 && re == 1.0).then_some(())?;
        (lhs.is_some() || has_flags(self.fastmath, mlirformat::dialects::arith::FastMathFlags::nnan)).then_some(())?;
        value(self.lhs)
    }
}

impl<'a> Fold<'a> for complex::NegOp {
    /// neg(neg(a)) → a
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        value(def::<complex::NegOp>(ssa, self.complex)?.complex)
    }
}

impl<'a> Fold<'a> for complex::LogOp {
    /// log(exp(a)) → a
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        value(def::<complex::ExpOp>(ssa, self.complex)?.complex)
    }
}

impl<'a> Fold<'a> for complex::ExpOp {
    /// exp(log(a)) → a
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        value(def::<complex::LogOp>(ssa, self.complex)?.complex)
    }
}

impl<'a> Fold<'a> for complex::ConjOp {
    /// conj(conj(a)) → a
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        value(def::<complex::ConjOp>(ssa, self.complex)?.complex)
    }
}
