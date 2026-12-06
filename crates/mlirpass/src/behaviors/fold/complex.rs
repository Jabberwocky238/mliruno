//! complex 方言的折叠与常量物化（MLIR `ComplexOps.cpp`）：`complex.constant` 的值是 `[实部, 虚部]` 两个元素的数组。

use mlircontext::{ApFloat, Attribute, FloatKind, IntoStatic, OpId, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, complex};

use alloc::vec;
use alloc::vec::Vec;

use super::{Fold, FoldTable, Folded, Materialize, has_flags};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<complex::ConstantOp>();
    t.add::<complex::BitcastOp>().add::<complex::CreateOp>().add::<complex::ReOp>().add::<complex::ImOp>();
    t.add::<complex::AddOp>().add::<complex::SubOp>().add::<complex::MulOp>().add::<complex::DivOp>();
    t.add::<complex::NegOp>().add::<complex::LogOp>().add::<complex::ExpOp>().add::<complex::ConjOp>();
    // `ComplexDialect::materializeConstant`：先 `complex.constant`，再 `arith.constant`
    t.materialize_with::<complex::ConstantOp>("complex");
    t.materialize_with::<arith::Constant>("complex");
}

fn value(v: ValueId) -> Option<Vec<Folded>> {
    Some(vec![Folded::Value(v)])
}

/// `v` 由 op `T` 定义时取出它
fn def<'a, T: Fold<'a>>(ssa: &SsaCfg<'a>, v: ValueId) -> Option<T> {
    ssa.get::<T>(ssa.defining_op(v)?)
}

/// 复数常量 `[实部, 虚部]` 的两个属性
fn parts<'c>(a: Option<&'c Attribute<'static>>) -> Option<&'c [Attribute<'static>]> {
    match a? {
        Attribute::Array(xs) if xs.len() == 2 => Some(xs),
        _ => None,
    }
}

/// 复数一部分的类型：不带类型的浮点字面量是 f64
fn part_type(a: &Attribute<'_>) -> Option<Type<'static>> {
    match a {
        Attribute::Float { ty: None, .. } => Some(Type::Float(FloatKind::F64)),
        a => a.own_type().map(IntoStatic::into_static),
    }
}

/// 浮点字面量的值（只用来判 0 / 1 / NaN）：十进制直接读，十六进制位模式（解析成 `Int` 变体）按类型解释（f80 / f128 读不出）
fn float(a: &Attribute<'static>) -> Option<f64> {
    let (Attribute::Float { lit, .. } | Attribute::Int { lit, .. }) = a else { return None };
    match lit.strip_prefix("0x").or_else(|| lit.strip_prefix("0X")) {
        Some(hex) => {
            let Type::Float(kind) = part_type(a)? else { return None };
            Some(ApFloat::from_bits(kind, u64::from_str_radix(hex, 16).ok()?)?.to_f64())
        }
        None => lit.parse().ok(),
    }
}

/// 复数常量的 (实部, 虚部)
fn floats(a: Option<&Attribute<'static>>) -> Option<(f64, f64)> {
    let xs = parts(a)?;
    Some((float(&xs[0])?, float(&xs[1])?))
}

/// `v` 由 `complex.constant` 定义时的 (实部, 虚部)
fn constant_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<(f64, f64)> {
    floats(Some(&def::<complex::ConstantOp>(ssa, v)?.value))
}

impl<'a> Fold<'a> for complex::ConstantOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        Some(vec![Folded::Attr(self.value.clone())])
    }
}

impl<'a> Materialize<'a> for complex::ConstantOp {
    /// `isBuildableWith`：类型是 complex，值是两个元素的数组，元素类型都是 complex 的元素类型
    fn materialize(value: &Attribute<'static>, ty: &Type<'a>) -> Option<Self> {
        let Type::Complex(elem) = ty else { return None };
        let Attribute::Array(parts) = value else { return None };
        let elem = (**elem).clone().into_static();
        (parts.len() == 2 && parts.iter().all(|p| part_type(p).as_ref() == Some(&elem))).then(|| Self {
            value: value.clone(),
            complex: ty.clone().into_static(),
            ..Default::default()
        })
    }
}

impl<'a> Fold<'a> for complex::BitcastOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        (*ssa.value_type(self.operand) == self.result).then_some(())?;
        value(self.operand)
    }
}

impl<'a> Fold<'a> for complex::CreateOp {
    /// create(re(x), im(x)) → x
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let (re, im) = (def::<complex::ReOp>(ssa, self.real)?, def::<complex::ImOp>(ssa, self.imaginary)?);
        (re.complex == im.complex).then_some(())?;
        value(re.complex)
    }
}

/// re / im：常量取对应的部分；create(a, b) 取对应的操作数
fn component(ssa: &SsaCfg<'_>, c: &[Option<Attribute<'static>>], v: ValueId, i: usize) -> Option<Vec<Folded>> {
    if let Some(xs) = parts(c.first()?.as_ref()) {
        return Some(vec![Folded::Attr(xs[i].clone())]);
    }
    let create = def::<complex::CreateOp>(ssa, v)?;
    value(if i == 0 { create.real } else { create.imaginary })
}

impl<'a> Fold<'a> for complex::ReOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        component(ssa, c, self.complex, 0)
    }
}

impl<'a> Fold<'a> for complex::ImOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        component(ssa, c, self.complex, 1)
    }
}

/// `v` 是 `complex.constant<0.0, 0.0>`
fn is_zero_constant(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    constant_of(ssa, v).is_some_and(|(re, im)| re == 0.0 && im == 0.0)
}

impl<'a> Fold<'a> for complex::AddOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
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
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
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
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        let (re, im) = constant_of(ssa, self.rhs)?;
        (im == 0.0 && re == 1.0).then_some(())?;
        value(self.lhs)
    }
}

impl<'a> Fold<'a> for complex::DivOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, c: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        // 左边是含 NaN 的常量 → <NaN, NaN>（用左边那个 NaN 部分）
        let lhs = floats(c.first()?.as_ref());
        if let Some((re, im)) = lhs
            && (re.is_nan() || im.is_nan())
        {
            let xs = parts(c[0].as_ref())?;
            let nan = xs[if re.is_nan() { 0 } else { 1 }].clone();
            return Some(vec![Folded::Attr(Attribute::Array(vec![nan.clone(), nan]))]);
        }
        // div(a, <1.0, 0.0>) → a：a 是（不含 NaN 的）常量，或带 nnan
        let (re, im) = floats(c.get(1)?.as_ref())?;
        (im == 0.0 && re == 1.0).then_some(())?;
        (lhs.is_some() || has_flags(&self.fastmath, &["nnan"])).then_some(())?;
        value(self.lhs)
    }
}

impl<'a> Fold<'a> for complex::NegOp {
    /// neg(neg(a)) → a
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        value(def::<complex::NegOp>(ssa, self.complex)?.complex)
    }
}

impl<'a> Fold<'a> for complex::LogOp {
    /// log(exp(a)) → a
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        value(def::<complex::ExpOp>(ssa, self.complex)?.complex)
    }
}

impl<'a> Fold<'a> for complex::ExpOp {
    /// exp(log(a)) → a
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        value(def::<complex::LogOp>(ssa, self.complex)?.complex)
    }
}

impl<'a> Fold<'a> for complex::ConjOp {
    /// conj(conj(a)) → a
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, _: &[Option<Attribute<'static>>]) -> Option<Vec<Folded>> {
        value(def::<complex::ConjOp>(ssa, self.complex)?.complex)
    }
}
