//! `tosa-to-linalg` (upstream `TosaToLinalg.cpp`): TOSA's elementwise ops as `linalg.generic`s
//! (broadcasting dynamic dims through `scf.if`), reductions as `linalg.reduce`, and reverse,
//! tile, argmax, gather, table, rescale, (r)fft2d, resize and identity
//!
//! Upstream's type converter only makes unsigned integers signless: the elementwise and gather
//! patterns take their operands signless (through a `builtin.unrealized_conversion_cast`, or the
//! value such a cast was made of) and a result whose type changes is cast back for its users.
//! No rollback in the driver: the elementwise patterns check what their body needs first.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, ApFloat, ApInt, Attribute, Const, Contains, Dim, FloatKind, Mapping, OpId, Scalar, Signedness, Type, ValueId, SSA};
use mlirformat::{arith, builtin, index, linalg, math, scf, tensor, tosa, Ofr};
use moremath::Executor;

use super::_linalg::{LinalgBuildRegistry, RegionLocs, L};
use super::tosa_to_tensor::{signless, TosaTensorRegistry, B};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, Except, InDialect, IsOp, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait TosaLinalgRegistry<'a>:
    LinalgBuildRegistry<'a>
    + TosaTensorRegistry<'a>
    + Contains<tosa::AddOp<'a>> + Contains<tosa::SubOp<'a>> + Contains<tosa::MulOp<'a>> + Contains<tosa::IntDivOp<'a>> + Contains<tosa::NegateOp<'a>> + Contains<tosa::PowOp<'a>> + Contains<tosa::ReciprocalOp<'a>> + Contains<tosa::RsqrtOp<'a>> + Contains<tosa::LogOp<'a>> + Contains<tosa::ExpOp<'a>> + Contains<tosa::AbsOp<'a>> + Contains<tosa::SinOp<'a>> + Contains<tosa::CosOp<'a>> + Contains<tosa::TanhOp<'a>> + Contains<tosa::ErfOp<'a>>
    + Contains<tosa::BitwiseAndOp<'a>> + Contains<tosa::BitwiseOrOp<'a>> + Contains<tosa::BitwiseNotOp<'a>> + Contains<tosa::BitwiseXorOp<'a>> + Contains<tosa::LogicalAndOp<'a>> + Contains<tosa::LogicalNotOp<'a>> + Contains<tosa::LogicalOrOp<'a>> + Contains<tosa::LogicalXorOp<'a>> + Contains<tosa::CastOp<'a>> + Contains<tosa::LogicalLeftShiftOp<'a>> + Contains<tosa::LogicalRightShiftOp<'a>> + Contains<tosa::ArithmeticRightShiftOp<'a>> + Contains<tosa::ClzOp<'a>> + Contains<tosa::SelectOp<'a>>
    + Contains<tosa::GreaterOp<'a>> + Contains<tosa::GreaterEqualOp<'a>> + Contains<tosa::EqualOp<'a>> + Contains<tosa::MaximumOp<'a>> + Contains<tosa::MinimumOp<'a>> + Contains<tosa::CeilOp<'a>> + Contains<tosa::FloorOp<'a>> + Contains<tosa::ClampOp<'a>> + Contains<tosa::SigmoidOp<'a>>
    + Contains<tosa::ReduceAllOp<'a>> + Contains<tosa::ReduceAnyOp<'a>> + Contains<tosa::ReduceMinOp<'a>> + Contains<tosa::ReduceMaxOp<'a>> + Contains<tosa::ReduceSumOp<'a>> + Contains<tosa::ReduceProductOp<'a>>
    + Contains<tosa::ReverseOp<'a>> + Contains<tosa::TileOp<'a>> + Contains<tosa::ArgMaxOp<'a>> + Contains<tosa::GatherOp<'a>> + Contains<tosa::TableOp<'a>> + Contains<tosa::RescaleOp<'a>> + Contains<tosa::RFFT2dOp<'a>> + Contains<tosa::FFT2dOp<'a>> + Contains<tosa::ResizeOp<'a>> + Contains<tosa::IdentityOp<'a>> + Contains<tosa::ApplyScaleOp<'a>> + Contains<tosa::ConstOp<'a>>
    + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::MinUI<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::FloorDivSI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Select<'a>> + Contains<arith::IndexCastUI<'a>>
    + Contains<math::PowFOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::RsqrtOp<'a>> + Contains<math::LogOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::CosOp<'a>> + Contains<math::TanhOp<'a>> + Contains<math::ErfOp<'a>> + Contains<math::CeilOp<'a>> + Contains<math::FloorOp<'a>> + Contains<math::RoundEvenOp<'a>> + Contains<math::CountLeadingZerosOp<'a>>
    + Contains<index::MulOp<'a>> + Contains<index::RemUOp<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> + Contains<linalg::Reduce<'a>> + Contains<linalg::Select<'a>>
    + mlirformat::Embed<tosa::TosaDialect<'a>>
{
}

impl<'a, O> TosaLinalgRegistry<'a> for O where
    O: LinalgBuildRegistry<'a>
        + TosaTensorRegistry<'a>
        + Contains<tosa::AddOp<'a>> + Contains<tosa::SubOp<'a>> + Contains<tosa::MulOp<'a>> + Contains<tosa::IntDivOp<'a>> + Contains<tosa::NegateOp<'a>> + Contains<tosa::PowOp<'a>> + Contains<tosa::ReciprocalOp<'a>> + Contains<tosa::RsqrtOp<'a>> + Contains<tosa::LogOp<'a>> + Contains<tosa::ExpOp<'a>> + Contains<tosa::AbsOp<'a>> + Contains<tosa::SinOp<'a>> + Contains<tosa::CosOp<'a>> + Contains<tosa::TanhOp<'a>> + Contains<tosa::ErfOp<'a>>
        + Contains<tosa::BitwiseAndOp<'a>> + Contains<tosa::BitwiseOrOp<'a>> + Contains<tosa::BitwiseNotOp<'a>> + Contains<tosa::BitwiseXorOp<'a>> + Contains<tosa::LogicalAndOp<'a>> + Contains<tosa::LogicalNotOp<'a>> + Contains<tosa::LogicalOrOp<'a>> + Contains<tosa::LogicalXorOp<'a>> + Contains<tosa::CastOp<'a>> + Contains<tosa::LogicalLeftShiftOp<'a>> + Contains<tosa::LogicalRightShiftOp<'a>> + Contains<tosa::ArithmeticRightShiftOp<'a>> + Contains<tosa::ClzOp<'a>> + Contains<tosa::SelectOp<'a>>
        + Contains<tosa::GreaterOp<'a>> + Contains<tosa::GreaterEqualOp<'a>> + Contains<tosa::EqualOp<'a>> + Contains<tosa::MaximumOp<'a>> + Contains<tosa::MinimumOp<'a>> + Contains<tosa::CeilOp<'a>> + Contains<tosa::FloorOp<'a>> + Contains<tosa::ClampOp<'a>> + Contains<tosa::SigmoidOp<'a>>
        + Contains<tosa::ReduceAllOp<'a>> + Contains<tosa::ReduceAnyOp<'a>> + Contains<tosa::ReduceMinOp<'a>> + Contains<tosa::ReduceMaxOp<'a>> + Contains<tosa::ReduceSumOp<'a>> + Contains<tosa::ReduceProductOp<'a>>
        + Contains<tosa::ReverseOp<'a>> + Contains<tosa::TileOp<'a>> + Contains<tosa::ArgMaxOp<'a>> + Contains<tosa::GatherOp<'a>> + Contains<tosa::TableOp<'a>> + Contains<tosa::RescaleOp<'a>> + Contains<tosa::RFFT2dOp<'a>> + Contains<tosa::FFT2dOp<'a>> + Contains<tosa::ResizeOp<'a>> + Contains<tosa::IdentityOp<'a>> + Contains<tosa::ApplyScaleOp<'a>> + Contains<tosa::ConstOp<'a>>
        + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::MinSI<'a>> + Contains<arith::MinUI<'a>> + Contains<arith::MinimumF<'a>> + Contains<arith::FloorDivSI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::CmpF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Select<'a>> + Contains<arith::IndexCastUI<'a>>
        + Contains<math::PowFOp<'a>> + Contains<math::AbsF<'a>> + Contains<math::RsqrtOp<'a>> + Contains<math::LogOp<'a>> + Contains<math::ExpOp<'a>> + Contains<math::SinOp<'a>> + Contains<math::CosOp<'a>> + Contains<math::TanhOp<'a>> + Contains<math::ErfOp<'a>> + Contains<math::CeilOp<'a>> + Contains<math::FloorOp<'a>> + Contains<math::RoundEvenOp<'a>> + Contains<math::CountLeadingZerosOp<'a>>
        + Contains<index::MulOp<'a>> + Contains<index::RemUOp<'a>> + Contains<scf::If<'a>> + Contains<scf::YieldOp<'a>> + Contains<linalg::Reduce<'a>> + Contains<linalg::Select<'a>>
        + mlirformat::Embed<tosa::TosaDialect<'a>>
{
}

fn elem<'a>(t: &Type<'a>) -> Type<'a> {
    t.element_type().clone()
}

fn float<'a>(v: f64, ty: &Type<'a>) -> Attribute<'a> {
    match ty {
        Type::Float(k) => ApFloat::from_f64(*k, v).map_or(Attribute::integer(v as i128, ty.clone()), |f| ap(f, ty)),
        _ => Attribute::integer(v as i128, ty.clone()),
    }
}

fn ap<'a>(v: ApFloat, ty: &Type<'a>) -> Attribute<'a> {
    Const::scalar(Scalar::Float(v), ty.clone()).into()
}

fn width(t: &Type<'_>) -> u32 {
    t.bit_width().unwrap_or(0)
}

fn smin(w: u32) -> i128 {
    -(1i128 << (w - 1))
}

fn smax(w: u32) -> i128 {
    (1i128 << (w - 1)) - 1
}

fn unsigned(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { signedness: Signedness::Unsigned, .. })
}

/// `arith.cmpf`'s predicate `uno`
const UNO: i64 = 14;

fn prop<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

fn flag<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> bool {
    matches!(prop(ssa, op, name), Some(Attribute::Bool(true) | Attribute::Unit))
}

/// The value of the `tosa.const` or `arith.constant` defining `v`
fn constant_of<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    let d = ssa.defining_op(v)?;
    ssa.get::<tosa::ConstOp<'a>>(d).map(|c| c.values.clone()).or_else(|| ssa.get::<arith::Constant<'a>>(d).map(|c| c.value.clone()))
}

fn zp_value<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    match Const::try_from(&constant_of(ssa, v)?).ok()?.at(0) {
        Scalar::Float(f) => Some(if f.is_zero() { 0 } else { -1 }),
        Scalar::Int(i) => Some(i.signed() as i64),
        _ => None,
    }
}

fn zp<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, i: usize) -> Option<i64> {
    zp_value(ssa, *ssa.operands(op).get(i)?)
}

fn nan_ignore<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    matches!(prop(ssa, op, "nan_mode"), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("IGNORE")))
}

fn attr_f64<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<ApFloat> {
    match Const::try_from(&prop(ssa, op, name)?).ok()?.values[0] {
        Scalar::Float(f) => Some(f),
        _ => None,
    }
}

fn attr_int<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<i128> {
    Const::try_from(&prop(ssa, op, name)?).ok()?.as_int().map(|i| i.signed())
}

fn axis<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> usize {
    attr_int(ssa, op, "axis").map_or(0, |a| a as usize)
}

fn dims_map(n: usize, dims: &[usize]) -> AffineMap {
    AffineMap { dims: n as u32, syms: 0, results: dims.iter().map(|d| AffineExpr::Dim(*d as u32)).collect() }
}

fn shape_type<'a>(n: usize) -> Type<'a> {
    Type::Extended(alloc::boxed::Box::new(mlircontext::Extended { name: "tosa.shape".into(), body: Some(alloc::format!("<{n}>").into()), params: Vec::new() }))
}

/// The elementwise tosa ops lowered to a `linalg.generic`
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pointwise {
    Add,
    Sub,
    Mul,
    Intdiv,
    Negate,
    Pow,
    Reciprocal,
    Rsqrt,
    Log,
    Exp,
    Abs,
    Sin,
    Cos,
    Tanh,
    Erf,
    BitwiseAnd,
    BitwiseOr,
    BitwiseNot,
    BitwiseXor,
    LogicalAnd,
    LogicalNot,
    LogicalOr,
    LogicalXor,
    Cast,
    LogicalLeftShift,
    LogicalRightShift,
    ArithmeticRightShift,
    Clz,
    Select,
    Greater,
    GreaterEqual,
    Equal,
    Maximum,
    Minimum,
    Ceil,
    Floor,
    Clamp,
    Sigmoid,
}

/// The tosa reductions, `tosa.argmax` taking the maximum
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reduce {
    All,
    Any,
    Min,
    Max,
    Sum,
    Product,
    ArgMax,
}

/// The binary scalar ops the bodies use
#[derive(Clone, Copy)]
enum A {
    AddF,
    AddI,
    SubF,
    SubI,
    MulF,
    MulI,
    DivF,
    DivSI,
    DivUI,
    AndI,
    OrI,
    XOrI,
    ShLI,
    ShRUI,
    ShRSI,
    MaxSI,
    MinSI,
    MaxUI,
    MinUI,
    MaximumF,
    MinimumF,
    FloorDivSI,
    PowF,
    IndexMul,
    IndexRemU,
}

/// The unary scalar ops the bodies use
#[derive(Clone, Copy)]
enum U {
    AbsF,
    NegF,
    Rsqrt,
    Log,
    Exp,
    Sin,
    Cos,
    Tanh,
    Erf,
    Ceil,
    Floor,
    RoundEven,
    Clz,
}

/// The scalar casts the bodies use
#[derive(Clone, Copy)]
enum C {
    ExtF,
    TruncF,
    ExtSI,
    ExtUI,
    TruncI,
    SIToFP,
    UIToFP,
    FPToSI,
    IndexCast,
    IndexCastUI,
}

type Pool = BTreeMap<i64, ValueId>;

impl<'a, O: TosaLinalgRegistry<'a>> L<'_, '_, 'a, O> {
    /// `lhs` `k` `rhs`, of type `result`
    fn a2(&mut self, k: A, lhs: ValueId, rhs: ValueId, result: Type<'a>) -> ValueId {
        let rw = &mut *self.rw;
        match k {
            A::AddF => rw.put(arith::AddF::default(), arith::AddF::state(arith::AddFParts { lhs, rhs, result }, Vec::new(), None)),
            A::AddI => rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs, rhs, result }, Vec::new(), None)),
            A::SubF => rw.put(arith::SubF::default(), arith::SubF::state(arith::SubFParts { lhs, rhs, result }, Vec::new(), None)),
            A::SubI => rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs, rhs, result }, Vec::new(), None)),
            A::MulF => rw.put(arith::MulF::default(), arith::MulF::state(arith::MulFParts { lhs, rhs, result }, Vec::new(), None)),
            A::MulI => rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs, rhs, result }, Vec::new(), None)),
            A::DivF => rw.put(arith::DivF::default(), arith::DivF::state(arith::DivFParts { lhs, rhs, result }, Vec::new(), None)),
            A::DivSI => rw.put(arith::DivSI::default(), arith::DivSI::state(arith::DivSIParts { lhs, rhs, result }, Vec::new(), None)),
            A::DivUI => rw.put(arith::DivUI::default(), arith::DivUI::state(arith::DivUIParts { lhs, rhs, result }, Vec::new(), None)),
            A::AndI => rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs, rhs, result }, Vec::new(), None)),
            A::OrI => rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs, rhs, result }, Vec::new(), None)),
            A::XOrI => rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs, rhs, result }, Vec::new(), None)),
            A::ShLI => rw.put(arith::ShLI::default(), arith::ShLI::state(arith::ShLIParts { lhs, rhs, result }, Vec::new(), None)),
            A::ShRUI => rw.put(arith::ShRUI::default(), arith::ShRUI::state(arith::ShRUIParts { lhs, rhs, result }, Vec::new(), None)),
            A::ShRSI => rw.put(arith::ShRSI::default(), arith::ShRSI::state(arith::ShRSIParts { lhs, rhs, result }, Vec::new(), None)),
            A::MaxSI => rw.put(arith::MaxSI::default(), arith::MaxSI::state(arith::MaxSIParts { lhs, rhs, result }, Vec::new(), None)),
            A::MinSI => rw.put(arith::MinSI::default(), arith::MinSI::state(arith::MinSIParts { lhs, rhs, result }, Vec::new(), None)),
            A::MaxUI => rw.put(arith::MaxUI::default(), arith::MaxUI::state(arith::MaxUIParts { lhs, rhs, result }, Vec::new(), None)),
            A::MinUI => rw.put(arith::MinUI::default(), arith::MinUI::state(arith::MinUIParts { lhs, rhs, result }, Vec::new(), None)),
            A::MaximumF => rw.put(arith::MaximumF::default(), arith::MaximumF::state(arith::MaximumFParts { lhs, rhs, result }, Vec::new(), None)),
            A::MinimumF => rw.put(arith::MinimumF::default(), arith::MinimumF::state(arith::MinimumFParts { lhs, rhs, result }, Vec::new(), None)),
            A::FloorDivSI => rw.put(arith::FloorDivSI::default(), arith::FloorDivSI::state(arith::FloorDivSIParts { lhs, rhs, result }, Vec::new(), None)),
            A::PowF => rw.put(math::PowFOp::default(), math::PowFOp::state(math::PowFOpParts { lhs, rhs, result }, Vec::new(), None)),
            A::IndexMul => rw.put(index::MulOp::default(), index::MulOp::state(index::MulOpParts { lhs, rhs, ty: result }, Vec::new(), None)),
            A::IndexRemU => rw.put(index::RemUOp::default(), index::RemUOp::state(index::RemUOpParts { lhs, rhs, ty: result }, Vec::new(), None)),
        }
    }

    /// `lhs` `k` `rhs`, of `lhs`'s type
    fn a(&mut self, k: A, lhs: ValueId, rhs: ValueId) -> ValueId {
        let t = self.ty(lhs);
        self.a2(k, lhs, rhs, t)
    }

    /// `k` of `operand`, of type `result`
    fn u1(&mut self, k: U, operand: ValueId, result: Type<'a>) -> ValueId {
        let rw = &mut *self.rw;
        match k {
            U::AbsF => rw.put(math::AbsF::default(), math::AbsF::state(math::AbsFParts { operand, result }, Vec::new(), None)),
            U::NegF => rw.put(arith::NegF::default(), arith::NegF::state(arith::NegFParts { operand, result }, Vec::new(), None)),
            U::Rsqrt => rw.put(math::RsqrtOp::default(), math::RsqrtOp::state(math::RsqrtOpParts { operand, result }, Vec::new(), None)),
            U::Log => rw.put(math::LogOp::default(), math::LogOp::state(math::LogOpParts { operand, result }, Vec::new(), None)),
            U::Exp => rw.put(math::ExpOp::default(), math::ExpOp::state(math::ExpOpParts { operand, result }, Vec::new(), None)),
            U::Sin => rw.put(math::SinOp::default(), math::SinOp::state(math::SinOpParts { operand, result }, Vec::new(), None)),
            U::Cos => rw.put(math::CosOp::default(), math::CosOp::state(math::CosOpParts { operand, result }, Vec::new(), None)),
            U::Tanh => rw.put(math::TanhOp::default(), math::TanhOp::state(math::TanhOpParts { operand, result }, Vec::new(), None)),
            U::Erf => rw.put(math::ErfOp::default(), math::ErfOp::state(math::ErfOpParts { operand, result }, Vec::new(), None)),
            U::Ceil => rw.put(math::CeilOp::default(), math::CeilOp::state(math::CeilOpParts { operand, result }, Vec::new(), None)),
            U::Floor => rw.put(math::FloorOp::default(), math::FloorOp::state(math::FloorOpParts { operand, result }, Vec::new(), None)),
            U::RoundEven => rw.put(math::RoundEvenOp::default(), math::RoundEvenOp::state(math::RoundEvenOpParts { operand, result }, Vec::new(), None)),
            U::Clz => rw.put(math::CountLeadingZerosOp::default(), math::CountLeadingZerosOp::state(math::CountLeadingZerosOpParts { operand, result }, Vec::new(), None)),
        }
    }

    /// `input` cast by `k` to `out`
    fn cv(&mut self, k: C, input: ValueId, out: Type<'a>) -> ValueId {
        let in_ty = self.ty(input);
        let rw = &mut *self.rw;
        match k {
            C::ExtF => rw.put(arith::ExtF::default(), arith::ExtF::state(arith::ExtFParts { input, in_ty, out }, Vec::new(), None)),
            C::TruncF => rw.put(arith::TruncF::default(), arith::TruncF::state(arith::TruncFParts { input, in_ty, out }, Vec::new(), None)),
            C::ExtSI => rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input, in_ty, out }, Vec::new(), None)),
            C::ExtUI => rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input, in_ty, out }, Vec::new(), None)),
            C::TruncI => rw.put(arith::TruncI::default(), arith::TruncI::state(arith::TruncIParts { input, in_ty, out }, Vec::new(), None)),
            C::SIToFP => rw.put(arith::SIToFP::default(), arith::SIToFP::state(arith::SIToFPParts { input, in_ty, out }, Vec::new(), None)),
            C::UIToFP => rw.put(arith::UIToFP::default(), arith::UIToFP::state(arith::UIToFPParts { input, in_ty, out }, Vec::new(), None)),
            C::FPToSI => rw.put(arith::FPToSI::default(), arith::FPToSI::state(arith::FPToSIParts { input, in_ty, out }, Vec::new(), None)),
            C::IndexCast => rw.put(arith::IndexCast::default(), arith::IndexCast::state(arith::IndexCastParts { input, in_ty, out }, Vec::new(), None)),
            C::IndexCastUI => rw.put(arith::IndexCastUI::default(), arith::IndexCastUI::state(arith::IndexCastUIParts { input, in_ty, out }, Vec::new(), None)),
        }
    }

    /// `arith.cmpf` of predicate `pred` (its enum is not exported: set as the property)
    fn cmpf(&mut self, pred: i64, lhs: ValueId, rhs: ValueId) -> ValueId {
        let mut c = arith::CmpF::default();
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
        let ty = self.ty(lhs);
        self.rw.put(c, arith::CmpF::state(arith::CmpFParts { lhs, rhs, ty, result: Type::int(1) }, Vec::new(), None))
    }

    /// `arith.cmpi` of predicate `pred`
    fn cmpi(&mut self, pred: i64, lhs: ValueId, rhs: ValueId) -> ValueId {
        let mut c = arith::CmpI::default();
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
        let ty = self.ty(lhs);
        self.rw.put(c, arith::CmpI::state(arith::CmpIParts { lhs, rhs, ty, result: Type::int(1) }, Vec::new(), None))
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId, result: Type<'a>) -> ValueId {
        let condition_ty = self.ty(condition);
        self.rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition, true_value, false_value, condition_ty, result }, Vec::new(), None))
    }

    fn ucast(&mut self, v: ValueId, to: Type<'a>) -> ValueId {
        let input_types = vec![self.ty(v)];
        let parts = builtin::UnrealizedConversionCastParts { inputs: vec![v], input_types, outputs: vec![to] };
        self.rw.put(builtin::UnrealizedConversionCast::default(), builtin::UnrealizedConversionCast::state(parts, Vec::new(), None))
    }

    fn extract(&mut self, tensor: ValueId, indices: Vec<ValueId>) -> ValueId {
        let tensor_ty = self.ty(tensor);
        let result = elem(&tensor_ty);
        self.rw.put(tensor::ExtractOp::default(), tensor::ExtractOp::state(tensor::ExtractOpParts { tensor, indices, tensor_ty, indices_ty: Type::Index, result }, Vec::new(), None))
    }

    /// A `tensor.empty` of type `result`
    fn empty_of(&mut self, dynamic: &[ValueId], result: Type<'a>) -> ValueId {
        let parts = tensor::EmptyOpParts { dynamic_sizes: dynamic.to_vec(), dynamic_sizes_ty: Type::Index, result };
        self.rw.put(tensor::EmptyOp::default(), tensor::EmptyOp::state(parts, Vec::new(), None))
    }

    /// `v` cast to `dest` (itself where it has that type: upstream's folded `tensor.cast`)
    fn tcast(&mut self, v: ValueId, dest: Type<'a>) -> ValueId {
        let source_ty = self.ty(v);
        if source_ty == dest {
            return v;
        }
        self.rw.put(tensor::CastOp::default(), tensor::CastOp::state(tensor::CastOpParts { source: v, source_ty, dest }, Vec::new(), None))
    }

    fn cint(&mut self, v: i128, ty: &Type<'a>) -> ValueId {
        self.constant(Attribute::integer(v, ty.clone()), ty.clone())
    }

    fn c32(&mut self, v: i64) -> ValueId {
        self.cint(i128::from(v as i32), &Type::int(32))
    }

    fn cfloat(&mut self, v: f64, ty: &Type<'a>) -> ValueId {
        self.constant(float(v, ty), ty.clone())
    }

    /// `v` signless (upstream's type conversion of an operand): the value an unrealized cast was
    /// made of where it has that type, else such a cast
    fn signless_operand(&mut self, v: ValueId) -> ValueId {
        let t = self.ty(v);
        let to = signless(&t);
        if to == t {
            return v;
        }
        let ssa = self.ssa();
        if let Some(c) = ssa.defining_op(v).filter(|d| ssa.get::<builtin::UnrealizedConversionCast<'a>>(*d).is_some()) {
            if let [src] = ssa.operands(c) {
                if *ssa.value_type(*src) == to {
                    return *src;
                }
            }
        }
        self.ucast(v, to)
    }

    /// `op` replaced by `vals`, each cast back to its result's type where it changed
    fn finish(&mut self, op: OpId, vals: &[ValueId]) {
        let mut out = Vec::new();
        for (i, v) in vals.iter().enumerate() {
            let orig = self.ssa().value_type(self.ssa().result(op, i)).clone();
            out.push(if self.ty(*v) == orig { *v } else { self.ucast(*v, orig) });
        }
        self.rw.replace_op(op, &out);
    }

    fn result_of(&self, op: OpId, i: usize) -> ValueId {
        self.ssa().result(op, i)
    }

    fn clamp_int(&mut self, v: ValueId, min: ValueId, max: ValueId, unsigned: bool) -> ValueId {
        let ty = self.ty(min);
        if unsigned {
            let a = self.a2(A::MaxUI, min, v, ty.clone());
            self.a2(A::MinUI, max, a, ty)
        } else {
            let a = self.a2(A::MaxSI, min, v, ty.clone());
            self.a2(A::MinSI, max, a, ty)
        }
    }

    fn clamp_float(&mut self, v: ValueId, min: ValueId, max: ValueId) -> ValueId {
        let a = self.a(A::MinimumF, v, max);
        self.a(A::MaximumF, a, min)
    }

    fn nan_check(&mut self, op: OpId, l: ValueId, r: ValueId, res: ValueId) -> ValueId {
        if !matches!(self.ty(l), Type::Float(_)) || !nan_ignore(self.ssa(), op) {
            return res;
        }
        let ln = self.cmpf(UNO, l, l);
        let rn = self.cmpf(UNO, r, r);
        let ty = self.ty(res);
        let x = self.select(ln, r, res, ty.clone());
        self.select(rn, l, x, ty)
    }

    fn pool_index(&mut self, pool: &mut Pool, i: i64) -> ValueId {
        if let Some(v) = pool.get(&i) {
            return *v;
        }
        let v = self.cidx(i);
        pool.insert(i, v);
        v
    }

    fn pool_dim(&mut self, pool: &mut Pool, t: ValueId, i: i64) -> ValueId {
        let index = self.pool_index(pool, i);
        let source_ty = self.ty(t);
        self.rw.put(tensor::DimOp::default(), tensor::DimOp::state(tensor::DimOpParts { source: t, index, source_ty, index_ty: Type::Index, result: Type::Index }, Vec::new(), None))
    }

    fn target_size(&mut self, pool: &mut Pool, ops: &[ValueId], d: usize) -> (Ofr, Option<ValueId>) {
        for o in ops {
            let s = self.ty(*o).dims().unwrap_or_default()[d];
            if s != Dim::DYNAMIC && s > 1 {
                return (Ofr::C(s), Some(*o));
            }
        }
        let dynamic: Vec<ValueId> = ops.iter().copied().filter(|o| self.ty(*o).dims().unwrap_or_default()[d] == Dim::DYNAMIC).collect();
        if dynamic.is_empty() {
            return (Ofr::C(1), Some(ops[0]));
        }
        let mut t = self.pool_dim(pool, dynamic[0], d as i64);
        if dynamic.len() == 1 {
            return (Ofr::V(t), Some(dynamic[0]));
        }
        for o in &dynamic[1..] {
            let n = self.pool_dim(pool, *o, d as i64);
            t = self.a(A::MaxUI, t, n);
        }
        (Ofr::V(t), None)
    }

    /// `operand`'s dynamic dim `d` broadcast to `target` where it is 1 (an `scf.if`)
    #[allow(clippy::too_many_arguments)]
    fn broadcast_dim(&mut self, anchor: OpId, pool: &mut Pool, operand: ValueId, d: usize, target: Ofr, master: Option<ValueId>) -> ValueId {
        let ot = self.ty(operand);
        let dims = ot.dims().unwrap_or_default();
        if dims[d] != Dim::DYNAMIC || Some(operand) == master {
            return operand;
        }
        let rank = dims.len();
        let bmap = AffineMap { dims: rank as u32, syms: 0, results: (0..rank as u32).map(|i| if i as usize == d { AffineExpr::Const(0) } else { AffineExpr::Dim(i) }).collect() };
        let maps = [bmap, AffineMap::identity(rank as u32)];
        let one = self.pool_index(pool, 1);
        let rs = self.pool_dim(pool, operand, d as i64);
        let need = self.cmpi(0, rs, one);
        let (then_region, else_region) = (self.region(anchor), self.region(anchor));
        let parts = scf::IfParts { condition: need, then_region, else_region, condition_ty: Type::int(1), results: vec![ot.clone()] };
        let if_op = self.rw.create(scf::If::default(), scf::If::state(parts, Vec::new(), None));
        let then = self.rw.create_block(then_region, &[]);
        let other = self.rw.create_block(else_region, &[]);
        let saved = self.rw.insertion();
        self.rw.set_end(then);
        let mut local = Pool::new();
        let mut shape = Vec::new();
        for (i, s) in dims.iter().enumerate() {
            shape.push(if i == d {
                target
            } else if *s == Dim::DYNAMIC {
                Ofr::V(self.pool_dim(&mut local, operand, i as i64))
            } else {
                Ofr::C(*s)
            });
        }
        let out = self.empty_mixed(&shape, elem(&ot));
        let out_ty = self.ty(out);
        let g = self.generic(anchor, core::slice::from_ref(&out_ty), &[operand], &[out], &maps, &vec![true; rank], |_, a| vec![a[0]]);
        let gr = self.result_of(g, 0);
        let cast = self.tcast(gr, ot.clone());
        let ct = self.ty(cast);
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vec![cast], results_ty: vec![ct] }, Vec::new(), None));
        self.rw.set_end(other);
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vec![operand], results_ty: vec![ot] }, Vec::new(), None));
        if let Some(at) = saved {
            self.rw.set_insertion(at);
        }
        self.result_of(if_op, 0)
    }

    fn dyn_dims_where(&mut self, v: ValueId, keep: impl Fn(usize, i64) -> bool) -> Vec<ValueId> {
        let dims = self.ty(v).dims().unwrap_or_default();
        dims.iter().enumerate().filter(|(i, d)| keep(*i, **d)).map(|(i, _)| i).collect::<Vec<_>>().into_iter().map(|i| self.tdim(v, i as i64)).collect()
    }

    fn index_to_float(&mut self, ty: &Type<'a>, v: ValueId) -> ValueId {
        let it = Type::int(if width(ty) > 32 { 64 } else { 32 });
        let i = self.cv(C::IndexCastUI, v, it);
        self.cv(C::UIToFP, i, ty.clone())
    }

    fn zero_tensor(&mut self, anchor: OpId, ty: &Type<'a>, dynamic: &[ValueId]) -> ValueId {
        let e = self.empty_of(dynamic, ty.clone());
        let et = elem(ty);
        let z = self.cfloat(0.0, &et);
        let f = self.fill(anchor, z, e, ty.clone());
        self.result_of(f, 0)
    }

    /// The batch dim of the first of `params` where only it is dynamic (none where all are static)
    fn dynamic_batch(&mut self, params: &[ValueId]) -> Option<Vec<ValueId>> {
        let dynamic: Vec<Vec<i64>> = params.iter().map(|p| self.ty(*p).dims().unwrap_or_default()).filter(|d| d.contains(&Dim::DYNAMIC)).collect();
        if dynamic.is_empty() {
            return Some(Vec::new());
        }
        if dynamic.iter().any(|d| d[1..].contains(&Dim::DYNAMIC)) {
            return None;
        }
        Some(vec![self.tdim(params[0], 0)])
    }

    fn apply_scale(&mut self, value: ValueId, multiplier: ValueId, shift: ValueId, rounding_mode: Attribute<'a>) -> ValueId {
        let (value_ty, multiplier_ty, shift_ty) = (self.ty(value), self.ty(multiplier), self.ty(shift));
        let parts = tosa::ApplyScaleOpParts { value, multiplier, shift, value_ty, multiplier_ty, shift_ty, output: Type::int(32) };
        self.rw.put(tosa::ApplyScaleOp { rounding_mode }, tosa::ApplyScaleOp::state(parts, Vec::new(), None))
    }

    fn expand_to(&mut self, ty: Type<'a>, src: ValueId, r: &[Vec<i64>]) -> ValueId {
        B { rw: &mut *self.rw }.expand(ty, src, r)
    }

    fn shape_of(&mut self, v: ValueId) -> Option<Vec<i64>> {
        B { rw: &mut *self.rw }.const_shape(v)
    }
}

/// The shift of a `tosa.mul` (0 where it is not a constant)
fn mul_shift<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> (bool, i64) {
    let c = constant_of(ssa, ssa.operand(op, 2)).and_then(|a| Const::try_from(&a).ok());
    (c.is_some(), c.and_then(|c| c.at(0).int()).map_or(0, |i| i.signed() as i64))
}

fn castable(src: &Type<'_>, dst: &Type<'_>) -> bool {
    matches!(src, Type::Float(_) | Type::Integer { .. }) && matches!(dst, Type::Float(_) | Type::Integer { .. })
}

/// Whether the body of `kind` can be built for `op` (upstream fails the pattern half way)
fn supported<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, kind: Pointwise, rt: &Type<'a>) -> bool {
    let et = elem(ssa.value_type(ssa.operand(op, 0)));
    let (f, i) = (matches!(et, Type::Float(_)), matches!(et, Type::Integer { .. }));
    let signless = matches!(et, Type::Integer { signedness: Signedness::Signless, .. });
    let i1 = et == Type::int(1);
    match kind {
        Pointwise::Abs | Pointwise::Add | Pointwise::Sub | Pointwise::Negate => f || i,
        Pointwise::Intdiv | Pointwise::BitwiseAnd | Pointwise::BitwiseOr | Pointwise::BitwiseNot | Pointwise::BitwiseXor | Pointwise::LogicalLeftShift | Pointwise::LogicalRightShift | Pointwise::ArithmeticRightShift | Pointwise::Clz => i,
        Pointwise::Reciprocal | Pointwise::Pow | Pointwise::Rsqrt | Pointwise::Log | Pointwise::Exp | Pointwise::Sin | Pointwise::Cos | Pointwise::Tanh | Pointwise::Erf | Pointwise::Ceil | Pointwise::Floor | Pointwise::Sigmoid => f,
        Pointwise::Mul => {
            if f {
                mul_shift(ssa, op).1 == 0
            } else {
                i
            }
        }
        Pointwise::LogicalAnd | Pointwise::LogicalNot | Pointwise::LogicalOr | Pointwise::LogicalXor => i1,
        Pointwise::Greater | Pointwise::GreaterEqual | Pointwise::Equal | Pointwise::Maximum | Pointwise::Minimum => f || signless,
        Pointwise::Select => matches!(elem(ssa.value_type(ssa.operand(op, 1))), Type::Float(_) | Type::Integer { .. }),
        Pointwise::Clamp => {
            if f {
                attr_f64(ssa, op, "min_val").is_some() && attr_f64(ssa, op, "max_val").is_some()
            } else {
                i && attr_int(ssa, op, "min_val").is_some() && attr_int(ssa, op, "max_val").is_some()
            }
        }
        Pointwise::Cast => castable(&et, rt),
    }
}

/// The scalar body of `kind` of the block arguments `args`, of element type `rt` (`supported`
/// said it can be built)
fn elementwise_body<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId, kind: Pointwise, args: &[ValueId], rt: &Type<'a>) -> ValueId {
    let ssa = l.ssa();
    let et = elem(ssa.value_type(ssa.operand(op, 0)));
    let is_f = matches!(et, Type::Float(_));
    let round = flag(ssa, op, "round");
    let rt = rt.clone();
    match kind {
        Pointwise::Abs if is_f => l.u1(U::AbsF, args[0], rt),
        Pointwise::Abs => {
            let z = l.cint(0, &et);
            let n = l.a(A::SubI, z, args[0]);
            l.a(A::MaxSI, args[0], n)
        }
        Pointwise::Add => l.a2(if is_f { A::AddF } else { A::AddI }, args[0], args[1], rt),
        Pointwise::Sub => l.a2(if is_f { A::SubF } else { A::SubI }, args[0], args[1], rt),
        Pointwise::Intdiv => l.a2(A::DivSI, args[0], args[1], rt),
        Pointwise::Reciprocal => {
            let one = l.cfloat(1.0, &et);
            l.a2(A::DivF, one, args[0], rt)
        }
        Pointwise::Mul => {
            let (constant, shift) = mul_shift(l.ssa(), op);
            if is_f {
                return l.a2(A::MulF, args[0], args[1], rt);
            }
            let (mut a, mut b) = (args[0], args[1]);
            if shift > 0 || !constant {
                let sconst = constant.then(|| l.cint(i128::from(shift), &Type::int(8)));
                let i32t = Type::int(32);
                if l.ty(a) != i32t {
                    a = l.cv(C::ExtSI, a, i32t.clone());
                }
                if l.ty(b) != i32t {
                    b = l.cv(C::ExtSI, b, i32t.clone());
                }
                let s = sconst.unwrap_or(args[2]);
                return l.apply_scale(a, b, s, Attribute::dialect("tosa.rounding_mode", "<SINGLE_ROUND>"));
            }
            let cw = width(&rt);
            if width(&l.ty(a)) < cw {
                a = l.cv(C::ExtSI, a, rt.clone());
            }
            if width(&l.ty(b)) < cw {
                b = l.cv(C::ExtSI, b, rt.clone());
            }
            l.a2(A::MulI, a, b, rt)
        }
        Pointwise::Negate => {
            if is_f {
                return l.u1(U::NegF, args[0], rt);
            }
            let (izp, ozp) = (zp(l.ssa(), op, 1), zp(l.ssa(), op, 2));
            let iw = width(&et);
            let (it, zp_add) = match (izp, ozp) {
                (Some(i), Some(o)) => {
                    let add = i + o;
                    let maxv = smax(iw) + i128::from(add.abs()) + 1;
                    let w = if maxv <= smax(16) { 16 } else if maxv <= smax(32) { 32 } else { 64 };
                    let t = Type::int(w);
                    let c = l.cint(i128::from(add), &t);
                    (t, c)
                }
                _ => {
                    let t = Type::int(64);
                    let (mut a1, mut a2) = (args[1], args[2]);
                    if l.ty(a1) != t {
                        a1 = l.cv(C::ExtSI, a1, t.clone());
                    }
                    if l.ty(a2) != t {
                        a2 = l.cv(C::ExtSI, a2, t.clone());
                    }
                    let s = l.a2(A::AddI, a1, a2, t.clone());
                    (t, s)
                }
            };
            let mut ext = args[0];
            if l.ty(ext) != it {
                ext = l.cv(C::ExtSI, ext, it.clone());
            }
            let sub = l.a(A::SubI, zp_add, ext);
            let mn = l.cint(smin(iw), &it);
            let mx = l.cint(smax(iw), &it);
            let c = l.clamp_int(sub, mn, mx, false);
            if it == et { c } else { l.cv(C::TruncI, c, et.clone()) }
        }
        Pointwise::BitwiseAnd | Pointwise::LogicalAnd => l.a2(A::AndI, args[0], args[1], rt),
        Pointwise::BitwiseOr | Pointwise::LogicalOr => l.a2(A::OrI, args[0], args[1], rt),
        Pointwise::BitwiseXor | Pointwise::LogicalXor => l.a2(A::XOrI, args[0], args[1], rt),
        Pointwise::BitwiseNot => {
            let ones = l.cint(-1, &et);
            l.a2(A::XOrI, args[0], ones, rt)
        }
        Pointwise::LogicalNot => {
            let one = l.cint(1, &et);
            l.a2(A::XOrI, args[0], one, rt)
        }
        Pointwise::LogicalLeftShift => l.a2(A::ShLI, args[0], args[1], rt),
        Pointwise::LogicalRightShift => l.a2(A::ShRUI, args[0], args[1], rt),
        Pointwise::ArithmeticRightShift => {
            let result = l.a2(A::ShRSI, args[0], args[1], rt.clone());
            if !round {
                return result;
            }
            let i1t = Type::int(1);
            let one = l.cint(1, &et);
            let zero = l.cint(0, &et);
            let i1z = l.cint(0, &i1t);
            let i1o = l.cint(1, &i1t);
            let gt = l.cmpi(4, args[1], zero);
            let sub = l.a2(A::SubI, args[1], one, rt.clone());
            let sh = l.a2(A::ShRSI, args[0], sub, rt.clone());
            let tr = l.cv(C::TruncI, sh, i1t.clone());
            let odd = l.a2(A::AndI, tr, i1o, i1t.clone());
            let should = l.select(gt, odd, i1z, i1t);
            let ext = l.cv(C::ExtUI, should, rt.clone());
            l.a2(A::AddI, result, ext, rt)
        }
        Pointwise::Clz => l.u1(U::Clz, args[0], et.clone()),
        Pointwise::Pow => l.a2(A::PowF, args[0], args[1], rt),
        Pointwise::Rsqrt => l.u1(U::Rsqrt, args[0], rt),
        Pointwise::Log => l.u1(U::Log, args[0], rt),
        Pointwise::Exp => l.u1(U::Exp, args[0], rt),
        Pointwise::Sin => l.u1(U::Sin, args[0], rt),
        Pointwise::Cos => l.u1(U::Cos, args[0], rt),
        Pointwise::Tanh => l.u1(U::Tanh, args[0], rt),
        Pointwise::Erf => l.u1(U::Erf, args[0], rt),
        Pointwise::Ceil => l.u1(U::Ceil, args[0], rt),
        Pointwise::Floor => l.u1(U::Floor, args[0], rt),
        Pointwise::Greater if is_f => l.cmpf(2, args[0], args[1]),
        Pointwise::Greater => l.cmpi(4, args[0], args[1]),
        Pointwise::GreaterEqual if is_f => l.cmpf(3, args[0], args[1]),
        Pointwise::GreaterEqual => l.cmpi(5, args[0], args[1]),
        Pointwise::Equal if is_f => l.cmpf(1, args[0], args[1]),
        Pointwise::Equal => l.cmpi(0, args[0], args[1]),
        Pointwise::Select => {
            let ty = l.ty(args[1]);
            l.select(args[0], args[1], args[2], ty)
        }
        Pointwise::Maximum if is_f => {
            let m = l.a(A::MaximumF, args[0], args[1]);
            l.nan_check(op, args[0], args[1], m)
        }
        Pointwise::Maximum => l.a(A::MaxSI, args[0], args[1]),
        Pointwise::Minimum if is_f => {
            let m = l.a(A::MinimumF, args[0], args[1]);
            l.nan_check(op, args[0], args[1], m)
        }
        Pointwise::Minimum => l.a(A::MinSI, args[0], args[1]),
        Pointwise::Clamp if is_f => {
            let Type::Float(k) = et else { return args[0] };
            let ssa = l.ssa();
            let (Some(lo), Some(hi)) = (attr_f64(ssa, op, "min_val"), attr_f64(ssa, op, "max_val")) else { return args[0] };
            let conv = |f: ApFloat| if f.kind == k { f } else { ApFloat::from_f64(k, f.to_f64()).unwrap_or(f) };
            let mn = l.constant(ap(conv(lo), &et), et.clone());
            let mx = l.constant(ap(conv(hi), &et), et.clone());
            let r = l.clamp_float(args[0], mn, mx);
            if !nan_ignore(l.ssa(), op) {
                return r;
            }
            let nan = l.cmpf(UNO, args[0], args[0]);
            l.select(nan, mn, r, et.clone())
        }
        Pointwise::Clamp => {
            let ssa = l.ssa();
            let (Some(mut lo), Some(mut hi)) = (attr_int(ssa, op, "min_val"), attr_int(ssa, op, "max_val")) else { return args[0] };
            let w = width(&et);
            let uns = unsigned(&et);
            let (rmin, rmax) = if uns {
                (0, if w <= 63 { (1i128 << w) - 1 } else { i128::from(i64::MAX) })
            } else if w <= 64 {
                (smin(w), smax(w))
            } else {
                (i128::from(i64::MIN), i128::from(i64::MAX))
            };
            if uns {
                lo = lo.rem_euclid(1i128 << w);
                hi = hi.rem_euclid(1i128 << w);
            }
            lo = lo.max(rmin).min(rmax);
            hi = hi.max(rmin).min(rmax);
            let t = Type::int(w);
            let mn = l.cint(lo, &t);
            let mx = l.cint(hi, &t);
            l.clamp_int(args[0], mn, mx, uns)
        }
        Pointwise::Sigmoid => {
            let one = l.cfloat(1.0, &et);
            let n = l.u1(U::NegF, args[0], rt.clone());
            let e = l.u1(U::Exp, n, rt.clone());
            let a = l.a2(A::AddF, e, one, rt.clone());
            l.a2(A::DivF, one, a, rt)
        }
        Pointwise::Cast => cast_body(l, args[0], &et, &rt),
    }
}

/// `arg` cast from `src` to `dst` as `tosa.cast` does (both float or integer)
fn cast_body<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, arg: ValueId, src: &Type<'a>, dst: &Type<'a>) -> ValueId {
    let (sf, df) = (matches!(src, Type::Float(_)), matches!(dst, Type::Float(_)));
    let (si, di) = (matches!(src, Type::Integer { .. }), matches!(dst, Type::Integer { .. }));
    let extend = width(src) < width(dst);
    let dst = dst.clone();
    if src == &dst {
        return arg;
    }
    let src_i1 = *src == Type::int(1);
    match () {
        _ if sf && df && extend => l.cv(C::ExtF, arg, dst),
        _ if sf && df => l.cv(C::TruncF, arg, dst),
        _ if src_i1 && df => l.cv(C::UIToFP, arg, dst),
        _ if src_i1 && di && extend => l.cv(C::ExtUI, arg, dst),
        _ if unsigned(src) && df => {
            let c = l.ucast(arg, Type::int(width(src)));
            l.cv(C::UIToFP, c, dst)
        }
        _ if si && df => l.cv(C::SIToFP, arg, dst),
        _ if sf && dst == Type::int(1) => {
            let z = l.cfloat(0.0, src);
            l.cmpf(13, arg, z)
        }
        _ if sf && di => {
            let Type::Float(k) = src else { return arg };
            let rounded = l.u1(U::RoundEven, arg, src.clone());
            let dw = width(&dst);
            let max_exp: i64 = match k {
                FloatKind::F16 => 15,
                FloatKind::F64 => 1023,
                _ => 127,
            };
            if i64::from(dw) - 1 > max_exp {
                let conv = l.cv(C::FPToSI, rounded, dst.clone());
                let pinf = l.cfloat(f64::INFINITY, src);
                let ninf = l.cfloat(f64::NEG_INFINITY, src);
                let over = l.cmpf(8, rounded, pinf);
                let under = l.cmpf(8, rounded, ninf);
                let imin = l.cint(smin(dw), &dst);
                let imax = l.cint(smax(dw), &dst);
                let mc = l.select(over, imax, conv, dst.clone());
                return l.select(under, imin, mc, dst);
            }
            let mant: u32 = match k {
                FloatKind::F16 => 11,
                FloatKind::BF16 => 8,
                FloatKind::F64 => 53,
                _ => 24,
            };
            let imin_fp = l.cfloat(smin(dw) as f64, src);
            if mant >= dw - 1 {
                let imax_fp = l.cfloat(smax(dw) as f64, src);
                let c = l.clamp_float(rounded, imin_fp, imax_fp);
                return l.cv(C::FPToSI, c, dst);
            }
            let plus1 = l.cfloat(smax(dw) as f64 + 1.0, src);
            let imax = l.cint(smax(dw), &dst);
            let mcf = l.a(A::MaximumF, rounded, imin_fp);
            let mc = l.cv(C::FPToSI, mcf, dst.clone());
            let over = l.cmpf(10, rounded, plus1);
            l.select(over, imax, mc, dst)
        }
        _ if si && dst == Type::int(1) => {
            let z = l.cint(0, &Type::int(width(src)));
            l.cmpi(1, arg, z)
        }
        _ if si && di && extend => l.cv(C::ExtSI, arg, dst),
        _ => l.cv(C::TruncI, arg, dst),
    }
}

/// An elementwise tosa op of `kind` as a `linalg.generic`
fn pointwise<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId, kind: Pointwise) -> bool {
    let ssa = l.ssa();
    let ranked = |v: &ValueId| ssa.value_type(*v).shape().is_some();
    if !ssa.operands(op).iter().all(ranked) || !ssa.results(op).iter().all(ranked) {
        return false;
    }
    let rt = signless(ssa.value_type(ssa.result(op, 0)));
    let re = elem(&rt);
    if !supported(ssa, op, kind, &re) {
        return false;
    }
    let take = match kind {
        Pointwise::Mul => {
            if constant_of(ssa, ssa.operand(op, 2)).is_some() { 2 } else { 3 }
        }
        Pointwise::Negate if zp(ssa, op, 1).is_some() || zp(ssa, op, 2).is_some() => 1,
        _ => ssa.operands(op).len(),
    };
    let n = ssa.operands(op).len();
    let originals: Vec<ValueId> = ssa.operands(op)[..take].to_vec();
    let ops: Vec<ValueId> = originals.iter().map(|v| l.signless_operand(*v)).collect();
    let mut pool = Pool::new();
    let rank = l.ty(ops[0]).dims().unwrap_or_default().len();
    let mut target = Vec::new();
    let mut masters = Vec::new();
    for d in 0..rank {
        let (t, m) = l.target_size(&mut pool, &ops, d);
        target.push(t);
        masters.push(m);
    }
    let mut bops = ops.clone();
    if ops.len() > 1 && ops.iter().any(|v| l.ty(*v).dims().unwrap_or_default().contains(&Dim::DYNAMIC)) {
        for v in bops.iter_mut() {
            for d in 0..rank {
                *v = l.broadcast_dim(op, &mut pool, *v, d, target[d], masters[d]);
            }
        }
    }
    let out = l.empty_mixed(&target, re.clone());
    let out_ty = l.ty(out);
    let rdims = rt.dims().unwrap_or_default();
    let mut maps: Vec<AffineMap> = bops
        .iter()
        .map(|v| {
            let s = l.ty(*v).dims().unwrap_or_default();
            AffineMap { dims: rank as u32, syms: 0, results: s.iter().enumerate().map(|(i, d)| if *d == 1 && rdims[i] != 1 { AffineExpr::Const(0) } else { AffineExpr::Dim(i as u32) }).collect() }
        })
        .collect();
    maps.push(AffineMap::identity(rank as u32));
    let g = l.generic(op, core::slice::from_ref(&out_ty), &bops, &[out], &maps, &vec![true; rank], |l, a| {
        let args = &a[..n.min(a.len())];
        vec![elementwise_body(l, op, kind, args, &re)]
    });
    let gr = l.result_of(g, 0);
    let cast = l.tcast(gr, rt);
    l.finish(op, &[cast]);
    true
}

fn reduce_init<'a>(kind: Reduce, et: &Type<'a>) -> Option<Attribute<'a>> {
    let f = matches!(et, Type::Float(_));
    let w = width(et);
    let k = if let Type::Float(k) = et { *k } else { FloatKind::F32 };
    Some(match (kind, f) {
        (Reduce::Sum, true) => float(0.0, et),
        (Reduce::Sum, false) => Attribute::integer(0, et.clone()),
        (Reduce::Product, true) => float(1.0, et),
        (Reduce::Product, false) => Attribute::integer(1, et.clone()),
        (Reduce::Min, true) => ap(ApFloat::largest(k, false), et),
        (Reduce::Min, false) => Attribute::integer(smax(w), et.clone()),
        (Reduce::Max | Reduce::ArgMax, true) => ap(ApFloat::largest(k, true), et),
        (Reduce::Max | Reduce::ArgMax, false) => Attribute::integer(smin(w), et.clone()),
        (Reduce::All, false) if w == 1 => Attribute::integer(1, et.clone()),
        (Reduce::Any, false) if w == 1 => Attribute::integer(0, et.clone()),
        _ => return None,
    })
}

/// The combiner of `kind` (`reduce_init` said there is one)
fn reduce_body<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, kind: Reduce, a: ValueId, b: ValueId, et: &Type<'a>) -> ValueId {
    let f = matches!(et, Type::Float(_));
    let k = match (kind, f) {
        (Reduce::Sum, true) => A::AddF,
        (Reduce::Sum, false) => A::AddI,
        (Reduce::Product, true) => A::MulF,
        (Reduce::Product, false) => A::MulI,
        (Reduce::Min, true) => A::MinimumF,
        (Reduce::Min, false) => A::MinSI,
        (Reduce::Max | Reduce::ArgMax, true) => A::MaximumF,
        (Reduce::Max | Reduce::ArgMax, false) => A::MaxSI,
        (Reduce::All, _) => A::AndI,
        (Reduce::Any, _) => A::OrI,
    };
    l.a(k, a, b)
}

/// A tosa reduction of `kind` as a `linalg.reduce`
fn reduce<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId, kind: Reduce) -> bool {
    let ssa = l.ssa();
    let input = ssa.operand(op, 0);
    let (it, rt) = (l.ty(input), l.ty(ssa.result(op, 0)));
    if it.shape().is_none() || rt.shape().is_none() {
        return false;
    }
    let axis = axis(ssa, op);
    let et = elem(&rt);
    let widen = kind == Reduce::Sum && matches!(et, Type::Float(FloatKind::BF16));
    let acc = if widen { Type::Float(FloatKind::F32) } else { et.clone() };
    let Some(init) = reduce_init(kind, &acc) else { return false };
    let nan_ignore = matches!(kind, Reduce::Min | Reduce::Max) && matches!(et, Type::Float(_)) && nan_ignore(ssa, op);
    let idims = it.dims().unwrap_or_default();
    let mut shape = Vec::new();
    let mut dyn_dims = Vec::new();
    for (i, d) in idims.iter().enumerate() {
        if i != axis {
            shape.push(*d);
            if *d == Dim::DYNAMIC {
                dyn_dims.push(l.tdim(input, i as i64));
            }
        }
    }
    let empty = l.empty(&shape, acc.clone(), &dyn_dims);
    let fv = l.constant(init, acc.clone());
    let et_ty = l.ty(empty);
    let fill = l.fill(op, fv, empty, et_ty);
    let filled = l.result_of(fill, 0);
    let mut inputs = vec![input];
    let mut outputs = vec![filled];
    if nan_ignore {
        let t = l.constant(Attribute::Bool(true), Type::int(1));
        let eb = l.empty(&shape, Type::int(1), &dyn_dims);
        let ebt = l.ty(eb);
        let f = l.fill(op, t, eb, ebt);
        inputs.push(input);
        outputs.push(l.result_of(f, 0));
    }
    let result: Vec<Type> = outputs.iter().map(|v| l.ty(*v)).collect();
    let combiner = l.region(op);
    let mut operands = inputs;
    operands.extend(&outputs);
    let operands_ty = operands.iter().map(|v| l.ty(*v)).collect();
    let parts = linalg::ReduceParts { operands, combiner, operands_ty, result };
    let red = l.rw.create(linalg::Reduce { dimensions: Attribute::dense_i64(&[axis as i64]) }, linalg::Reduce::state(parts, Vec::new(), None));
    let acc_b = acc.clone();
    l.structured(red, RegionLocs::Operands, |l, a| {
        let mut x = a[0];
        let y = if nan_ignore { a[2] } else { a[1] };
        if l.ty(x) != acc_b {
            x = l.cv(C::ExtF, x, acc_b.clone());
        }
        let r = reduce_body(l, kind, x, y, &acc_b);
        if nan_ignore {
            let nan = l.cmpf(UNO, a[0], a[0]);
            let s = l.select(nan, a[2], r, acc_b.clone());
            let flag = l.a(A::AndI, a[3], nan);
            vec![s, flag]
        } else {
            vec![r]
        }
    });
    let mut res = l.result_of(red, 0);
    if nan_ignore {
        let Type::Float(k) = acc else { return false };
        let nv = l.constant(ap(ApFloat::nan(k), &acc), acc.clone());
        let en = l.empty(&shape, acc.clone(), &dyn_dims);
        let ent = l.ty(en);
        let nf = l.fill(op, nv, en, ent);
        let nft = l.result_of(nf, 0);
        let fe = l.empty(&shape, acc.clone(), &dyn_dims);
        let fet = l.ty(fe);
        let flag = l.result_of(red, 1);
        let region = l.region(op);
        let inputs = vec![flag, nft, res];
        let inputs_ty = inputs.iter().map(|v| l.ty(*v)).collect();
        let parts = linalg::SelectParts { inputs, outputs: vec![fe], region, inputs_ty, outputs_ty: vec![fet.clone()], result_tensors: vec![fet] };
        let sel = l.rw.create(linalg::Select::default(), linalg::Select::state(parts, Vec::new(), None));
        l.structured(sel, RegionLocs::Unknown, |l, a| {
            let ty = l.ty(a[1]);
            vec![l.select(a[0], a[1], a[2], ty)]
        });
        res = l.result_of(sel, 0);
    }
    if widen {
        let re = l.empty(&shape, et.clone(), &dyn_dims);
        let ret = l.ty(re);
        let r = shape.len() as u32;
        let id = AffineMap::identity(r);
        let g = l.generic(op, core::slice::from_ref(&ret), &[res], &[re], &[id.clone(), id], &vec![true; r as usize], |l, a| vec![l.cv(C::TruncF, a[0], et.clone())]);
        res = l.result_of(g, 0);
    }
    let n = l.ty(res).dims().unwrap_or_default().len();
    let mut reassoc: Vec<Vec<i64>> = (0..n).map(|i| vec![if i > axis { i as i64 + 1 } else { i as i64 }]).collect();
    if n != 0 {
        let e = if axis < n { axis } else { n - 1 };
        reassoc[e].push(e as i64 + 1);
    }
    let v = l.expand_to(rt, res, &reassoc);
    l.finish(op, &[v]);
    true
}

fn reverse<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let input = ssa.operand(op, 0);
    let rt = l.ty(ssa.result(op, 0));
    let it = l.ty(input);
    let axis = axis(ssa, op);
    let dyn_dims = l.dyn_dims_where(input, |_, d| d == Dim::DYNAMIC);
    let size = l.tdim(input, axis as i64);
    let empty = l.empty_of(&dyn_dims, it);
    let rank = rt.dims().unwrap_or_default().len();
    let g = l.generic(op, core::slice::from_ref(&rt), &[], &[empty], &[AffineMap::identity(rank as u32)], &vec![true; rank], |l, _| {
        let mut idx = Vec::new();
        for i in 0..rank {
            let mut v = l.index(i as i64);
            if i == axis {
                let one = l.cidx(1);
                let m = l.a(A::SubI, size, one);
                v = l.a(A::SubI, m, v);
            }
            idx.push(v);
        }
        vec![l.extract(input, idx)]
    });
    let r = l.result_of(g, 0);
    l.finish(op, &[r]);
    true
}

fn tile<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let (input, mv) = (ssa.operand(op, 0), ssa.operand(op, 1));
    let rt = l.ty(ssa.result(op, 0));
    let Some(multiples) = l.shape_of(mv) else { return false };
    let it = l.ty(input);
    let shape = it.dims().unwrap_or_default();
    let rank = shape.len();
    if multiples.len() < rank {
        return false;
    }
    let mut gshape = Vec::new();
    for i in 0..rank {
        gshape.push(if multiples[i] == -1 { Dim::DYNAMIC } else { multiples[i] });
        gshape.push(shape[i]);
    }
    let dyn_dims = l.dyn_dims_where(input, |i, d| d == Dim::DYNAMIC || multiples[i] == -1);
    let empty = l.empty(&gshape, elem(&it), &dyn_dims);
    let read = dims_map(rank * 2, &(0..rank).map(|i| i * 2 + 1).collect::<Vec<_>>());
    let gt = Type::tensor(&gshape, elem(&it));
    let g = l.generic(op, core::slice::from_ref(&gt), &[input], &[empty], &[read, AffineMap::identity(gshape.len() as u32)], &vec![true; gshape.len()], |_, a| vec![a[0]]);
    let gr = l.result_of(g, 0);
    let rdims: Vec<i64> = rt.dims().unwrap_or_default().iter().map(|d| if *d == Dim::DYNAMIC { -1 } else { *d }).collect();
    let values = rdims.iter().map(|x| Scalar::Int(ApInt::new(64, i128::from(*x)))).collect();
    let attr = Const { ty: Type::tensor(&[rdims.len() as i64], Type::Index), values, elements: true };
    let sv = l.rw.put(tosa::ConstShapeOp { values: attr.into() }, tosa::ConstShapeOp::state(tosa::ConstShapeOpParts { output: shape_type(rdims.len()) }, Vec::new(), None));
    let (input1_ty, shape_ty) = (l.ty(gr), l.ty(sv));
    let parts = tosa::ReshapeOpParts { input1: gr, shape: sv, input1_ty, shape_ty, output: rt };
    l.rw.replace_with(op, tosa::ReshapeOp::default(), tosa::ReshapeOp::state(parts, Vec::new(), None));
    true
}

fn argmax<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let input = ssa.operand(op, 0);
    let it = l.ty(input);
    let rt = l.ty(ssa.result(op, 0));
    let (ie, oe) = (elem(&it), elem(&rt));
    let axis = axis(ssa, op);
    let nan_ignore = nan_ignore(ssa, op);
    if !matches!(oe, Type::Integer { .. }) || !matches!(ie, Type::Float(_) | Type::Integer { .. }) {
        return false;
    }
    let Some(init) = reduce_init(Reduce::ArgMax, &ie) else { return false };
    let rshape = rt.dims().unwrap_or_default();
    let max_ty = Type::tensor(&rshape, ie.clone());
    let dyn_dims = l.dyn_dims_where(input, |i, d| d == Dim::DYNAMIC && i != axis);
    let ei = l.empty(&rshape, oe.clone(), &dyn_dims);
    let zero = l.cint(0, &oe);
    let fi = l.fill(op, zero, ei, rt.clone());
    let fi = l.result_of(fi, 0);
    let em = l.empty(&rshape, ie.clone(), &dyn_dims);
    let mv = l.constant(init, ie.clone());
    let fm = l.fill(op, mv, em, max_ty.clone());
    let fm = l.result_of(fm, 0);
    let rank = it.dims().unwrap_or_default().len();
    let dst: Vec<usize> = (0..rank).filter(|i| *i != axis).collect();
    let maps = [dims_map(rank, &(0..rank).collect::<Vec<_>>()), dims_map(rank, &dst), dims_map(rank, &dst)];
    let iters: Vec<bool> = (0..rank).map(|i| i != axis).collect();
    let g = l.generic(op, &[rt, max_ty], &[input], &[fi, fm], &maps, &iters, |l, a| {
        let (new_v, old_i, old_v) = (a[0], a[1], a[2]);
        let ix = l.index(axis as i64);
        let new_i = l.cv(C::IndexCast, ix, oe.clone());
        let pred = if matches!(ie, Type::Float(_)) {
            if nan_ignore {
                l.cmpf(2, new_v, old_v)
            } else {
                let gt = l.cmpf(9, new_v, old_v);
                let ord = l.cmpf(7, old_v, old_v);
                l.a2(A::AndI, gt, ord, Type::int(1))
            }
        } else {
            l.cmpi(4, new_v, old_v)
        };
        let rm = l.select(pred, new_v, old_v, ie.clone());
        let ri = l.select(pred, new_i, old_i, oe.clone());
        vec![ri, rm]
    });
    let r = l.result_of(g, 0);
    l.finish(op, &[r]);
    true
}

fn gather<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let (v0, i0) = (ssa.operand(op, 0), ssa.operand(op, 1));
    if ssa.value_type(v0).shape().is_none() || ssa.value_type(ssa.result(op, 0)).shape().is_none() {
        return false;
    }
    let rt = signless(ssa.value_type(ssa.result(op, 0)));
    let values = l.signless_operand(v0);
    let indices = l.signless_operand(i0);
    let mut dyn_dims = Vec::new();
    for (v, d) in [(values, 0), (indices, 1), (values, 2)] {
        if let Ofr::V(x) = l.mixed_size(v, d) {
            dyn_dims.push(x);
        }
    }
    let empty = l.empty(&rt.dims().unwrap_or_default(), elem(&rt), &dyn_dims);
    let rank = rt.dims().unwrap_or_default().len();
    let maps = [dims_map(rank, &[0, 1]), AffineMap::identity(rank as u32)];
    let g = l.generic(op, core::slice::from_ref(&rt), &[indices], &[empty], &maps, &vec![true; rank], |l, a| {
        let i0 = l.index(0);
        let i1 = l.cv(C::IndexCast, a[0], Type::Index);
        let i2 = l.index(2);
        vec![l.extract(values, vec![i0, i1, i2])]
    });
    let r = l.result_of(g, 0);
    l.finish(op, &[r]);
    true
}

fn table<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let (input, table) = (ssa.operand(op, 0), ssa.operand(op, 1));
    let it = l.ty(input);
    let rt = l.ty(ssa.result(op, 0));
    let (ie, te, re) = (elem(&it), elem(&l.ty(table)), elem(&rt));
    let i8 = ie == Type::int(8) && te == Type::int(8) && re == Type::int(8);
    let i16 = ie == Type::int(16) && te == Type::int(16) && re == Type::int(32);
    if !i8 && !i16 {
        return false;
    }
    let rank = rt.dims().unwrap_or_default().len();
    let dyn_dims = l.dyn_dims_where(input, |i, d| i < rank && d == Dim::DYNAMIC);
    let empty = l.empty(&rt.dims().unwrap_or_default(), re, &dyn_dims);
    let id = AffineMap::identity(rank as u32);
    let g = l.generic(op, core::slice::from_ref(&rt), &[input], &[empty], &[id.clone(), id], &vec![true; rank], |l, a| {
        let i32t = Type::int(32);
        if i8 {
            let ix = l.cv(C::IndexCast, a[0], Type::Index);
            let off = l.cidx(128);
            let ix = l.a(A::AddI, ix, off);
            return vec![l.extract(table, vec![ix])];
        }
        let ext = l.cv(C::ExtSI, a[0], i32t.clone());
        let off = l.c32(32768);
        let seven = l.c32(7);
        let one = l.c32(1);
        let mask = l.c32(127);
        let add = l.a(A::AddI, ext, off);
        let ix = l.a(A::ShRUI, add, seven);
        let frac = l.a(A::AndI, add, mask);
        let ix1 = l.a(A::AddI, ix, one);
        let ix = l.cv(C::IndexCast, ix, Type::Index);
        let ix1 = l.cv(C::IndexCast, ix1, Type::Index);
        let base = l.extract(table, vec![ix]);
        let next = l.extract(table, vec![ix1]);
        let base = l.cv(C::ExtSI, base, i32t.clone());
        let next = l.cv(C::ExtSI, next, i32t);
        let bs = l.a(A::ShLI, base, seven);
        let diff = l.a(A::SubI, next, base);
        let ds = l.a(A::MulI, diff, frac);
        vec![l.a(A::AddI, bs, ds)]
    });
    let r = l.result_of(g, 0);
    l.finish(op, &[r]);
    true
}

/// The values of the constant defining `v` as `i32`s
fn const_i32s<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Vec<i32>> {
    let c = Const::try_from(&constant_of(ssa, v)?).ok()?;
    let n = c.ty.element_count()?;
    (0..n).map(|i| c.at(i).int().map(|x| x.signed() as i32)).collect()
}

/// What `tosa.rescale` reads its multiplier or shift from: a scalar constant, or a generic input
struct ScaleArg {
    constant: Option<ValueId>,
    arg: usize,
}

#[allow(clippy::too_many_arguments)]
fn rescale_arg<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, inputs: &mut Vec<ValueId>, maps: &mut Vec<AffineMap>, vals: Option<&[i32]>, operand: ValueId, shift: bool, rank: usize) -> ScaleArg {
    let last = dims_map(rank, &[rank - 1]);
    let et = Type::int(if shift { 8 } else { 32 });
    let v = |x: i32| if shift { i128::from(x as i8) } else { i128::from(x) };
    match vals {
        Some([x]) => return ScaleArg { constant: Some(l.cint(v(*x), &et)), arg: maps.len() - 1 },
        Some(vals) => {
            let ty = Type::tensor(&[vals.len() as i64], et.clone());
            let w = if shift { 8 } else { 32 };
            let values = vals.iter().map(|x| Scalar::Int(ApInt::new(w, v(*x)))).collect();
            let attr: Attribute = Const { ty: ty.clone(), values, elements: true }.into();
            inputs.push(l.constant(attr, ty));
            maps.push(last);
        }
        None => {
            let d = l.ty(operand).dims().unwrap_or_default();
            if d.first() == Some(&1) && !d.contains(&Dim::DYNAMIC) {
                let t = Type::tensor(&[], elem(&l.ty(operand)));
                inputs.push(l.collapse(operand, &[], t));
                maps.push(AffineMap { dims: rank as u32, syms: 0, results: Vec::new() });
            } else {
                inputs.push(operand);
                maps.push(last);
            }
        }
    }
    ScaleArg { constant: None, arg: maps.len() - 1 }
}

/// A zero point of the rescale's body: the constant, or the (extended) block argument
fn rescale_zp<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, vt: &Type<'a>, zp: Option<i64>, a: &[ValueId], arg: usize, out: bool) -> ValueId {
    let bw = width(vt);
    let aw = if out { 32 } else { bw.max(32) };
    let et = Type::int(aw);
    let Some(z) = zp else {
        let mut r = a[arg];
        let zt = l.ty(r);
        if width(&zt) < aw {
            if unsigned(&zt) {
                r = l.ucast(r, Type::int(width(&zt)));
                return l.cv(C::ExtUI, r, et);
            }
            return l.cv(C::ExtSI, r, et);
        }
        return r;
    };
    l.cint(i128::from(z), &et)
}

fn rescale<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let mode = match prop(ssa, op, "rounding_mode") {
        Some(Attribute::Extended { ext, .. }) => alloc::string::String::from(ext.body.as_deref().unwrap_or("")),
        _ => return false,
    };
    let (scale32, in_unsigned, out_unsigned) = (flag(ssa, op, "scale32"), flag(ssa, op, "input_unsigned"), flag(ssa, op, "output_unsigned"));
    if mode.contains("INEXACT_ROUND") || (mode.contains("DOUBLE_ROUND") && !scale32) {
        return false;
    }
    let ops: Vec<ValueId> = ssa.operands(op).to_vec();
    let input = ops[0];
    let it = l.ty(input);
    let ot = l.ty(ssa.result(op, 0));
    if !matches!(elem(&it), Type::Integer { .. }) {
        return false;
    }
    let rank = it.dims().unwrap_or_default().len();
    if rank == 0 {
        return false;
    }
    let zpv = |i: usize, uns: bool| -> Option<i64> {
        let c = Const::try_from(&constant_of(ssa, ops[i])?).ok()?;
        Some(match c.at(0) {
            Scalar::Float(f) => {
                if f.is_zero() {
                    0
                } else {
                    -1
                }
            }
            Scalar::Int(x) => {
                if uns {
                    x.unsigned() as i64
                } else {
                    x.signed() as i64
                }
            }
            _ => return None,
        })
    };
    let (izp, ozp) = (zpv(3, in_unsigned), zpv(4, out_unsigned));
    let (mc, sc) = (const_i32s(ssa, ops[1]), const_i32s(ssa, ops[2]));
    let (mvals, svals, double) = match (mc, sc) {
        (Some(mut m), Some(mut s)) => {
            for i in 0..m.len().min(s.len()) {
                if s[i] > 63 {
                    s[i] = 0;
                    m[i] = 0;
                }
            }
            let d = mode.contains("DOUBLE_ROUND") && s.iter().any(|v| *v > 31);
            (Some(m), Some(s), d)
        }
        // the constants taken as such only where both are
        _ => (None, None, mode.contains("DOUBLE_ROUND")),
    };
    let dyn_dims = l.dyn_dims_where(input, |i, _| ot.dims().unwrap_or_default().get(i) == Some(&Dim::DYNAMIC));
    let mut inputs = vec![input];
    let mut maps = vec![AffineMap::identity(rank as u32)];
    let m = rescale_arg(l, &mut inputs, &mut maps, mvals.as_deref(), ops[1], false, rank);
    let s = rescale_arg(l, &mut inputs, &mut maps, svals.as_deref(), ops[2], true, rank);
    let bcast = AffineMap { dims: rank as u32, syms: 0, results: Vec::new() };
    let mut iarg = 0;
    if izp.is_none() {
        let t = Type::tensor(&[], elem(&l.ty(ops[3])));
        inputs.push(l.collapse(ops[3], &[], t));
        maps.push(bcast.clone());
        iarg = maps.len() - 1;
    }
    let mut oarg = 0;
    if ozp.is_none() {
        let t = Type::tensor(&[], elem(&l.ty(ops[4])));
        inputs.push(l.collapse(ops[4], &[], t));
        maps.push(bcast);
        oarg = maps.len() - 1;
    }
    maps.push(AffineMap::identity(rank as u32));
    let empty = l.empty(&ot.dims().unwrap_or_default(), elem(&ot), &dyn_dims);
    let rmode = Attribute::dialect("tosa.rounding_mode", if double { "<DOUBLE_ROUND>" } else { "<SINGLE_ROUND>" });
    let g = l.generic(op, core::slice::from_ref(&ot), &inputs, &[empty], &maps, &vec![true; rank], |l, a| {
        let mut v = a[0];
        let vt = l.ty(v);
        let izv = rescale_zp(l, &vt, izp, a, iarg, false);
        let ozv = rescale_zp(l, &vt, ozp, a, oarg, true);
        let out_t = l.ty(a[a.len() - 1]);
        let ow = width(&out_t);
        let mv = m.constant.unwrap_or(a[m.arg]);
        let sv = s.constant.unwrap_or(a[s.arg]);
        let i32t = Type::int(32);
        if unsigned(&vt) {
            v = l.ucast(v, Type::int(width(&vt)));
        }
        if width(&vt) < 32 {
            v = l.cv(if in_unsigned { C::ExtUI } else { C::ExtSI }, v, i32t.clone());
        }
        v = l.a(A::SubI, v, izv);
        v = l.apply_scale(v, mv, sv, rmode);
        v = l.a(A::AddI, v, ozv);
        let (lo, hi) = if out_unsigned { (0, (1i128 << ow) - 1) } else { (smin(ow), smax(ow)) };
        let (lo, hi) = (i128::from(lo as i32), i128::from(hi as i32));
        let mn = l.cint(lo, &i32t);
        let mx = l.cint(hi, &i32t);
        v = l.clamp_int(v, mn, mx, false);
        if ow < 32 {
            v = l.cv(C::TruncI, v, Type::int(ow));
        }
        if unsigned(&out_t) {
            v = l.ucast(v, out_t);
        }
        vec![v]
    });
    let r = l.result_of(g, 0);
    l.finish(op, &[r]);
    true
}

/// A (`real`-input, `inverse`) 2-D FFT as a `linalg.generic`
fn fft<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId, real: bool) -> bool {
    let ssa = l.ssa();
    let ranked = |v: &ValueId| ssa.value_type(*v).shape().is_some();
    if !ssa.operands(op).iter().all(ranked) || !ssa.results(op).iter().all(ranked) {
        return false;
    }
    let inverse = !real && prop(ssa, op, "inverse").is_some_and(|a| a != Attribute::Bool(false));
    let inputs: Vec<ValueId> = ssa.operands(op).to_vec();
    let results: Vec<Type> = ssa.results(op).iter().map(|r| ssa.value_type(*r).clone()).collect();
    let input = inputs[0];
    let et = elem(&l.ty(input));
    if !matches!(et, Type::Float(_)) {
        return false;
    }
    let mut dims = l.mixed_sizes(input);
    if real {
        dims[2] = match dims[2] {
            Ofr::C(c) => Ofr::C(c / 2 + 1),
            Ofr::V(v) => {
                let two = l.cidx(2);
                let one = l.cidx(1);
                let d = l.a2(A::DivUI, v, two, Type::Index);
                Ofr::V(l.a2(A::AddI, d, one, Type::Index))
            }
        };
    }
    let shape: Vec<i64> = dims.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
    let dynamic: Vec<ValueId> = dims.iter().filter_map(|s| if let Ofr::V(v) = s { Some(*v) } else { None }).collect();
    let out_ty = Type::tensor(&shape, et.clone());
    let outs = [l.zero_tensor(op, &out_ty, &dynamic), l.zero_tensor(op, &out_ty, &dynamic)];
    let (inm, outm) = (dims_map(5, &[0, 3, 4]), dims_map(5, &[0, 1, 2]));
    let mut maps = vec![inm; inputs.len()];
    maps.extend([outm.clone(), outm]);
    let fold_dim = |l: &mut L<'_, '_, 'a, O>, i: usize| match l.mixed_size(input, i) {
        Ofr::C(c) => l.cidx(c),
        Ofr::V(v) => v,
    };
    let dim_h = fold_dim(l, 1);
    let dim_w = fold_dim(l, 2);
    let two_pi = l.cfloat(core::f64::consts::TAU, &et);
    let ch = l.index_to_float(&et, dim_h);
    let cw = l.index_to_float(&et, dim_w);
    let n = inputs.len();
    let g = l.generic(op, &results, &inputs, &outs, &maps, &[true, true, true, false, false], |l, a| {
        let (sr, si) = (a[n], a[n + 1]);
        let [oy, ox, iy, ix] = [1, 2, 3, 4].map(|d| l.index(d));
        let yy = l.a(A::IndexMul, iy, oy);
        let xx = l.a(A::IndexMul, ix, ox);
        let yr = l.a(A::IndexRemU, yy, dim_h);
        let xr = l.a(A::IndexRemU, xx, dim_w);
        let yf = l.index_to_float(&et, yr);
        let xf = l.index_to_float(&et, xr);
        let yc = l.a(A::DivF, yf, ch);
        let xc = l.a(A::DivF, xf, cw);
        let s = l.a(A::AddF, yc, xc);
        let mut angle = l.a(A::MulF, two_pi, s);
        if real {
            let cos = l.u1(U::Cos, angle, et.clone());
            let sin = l.u1(U::Sin, angle, et.clone());
            let rc = l.a(A::MulF, a[0], cos);
            let ic = l.a(A::MulF, a[0], sin);
            let r = l.a(A::AddF, sr, rc);
            let i = l.a(A::SubF, si, ic);
            return vec![r, i];
        }
        if inverse {
            let m1 = l.cfloat(-1.0, &et);
            angle = l.a(A::MulF, angle, m1);
        }
        let cos = l.u1(U::Cos, angle, et.clone());
        let sin = l.u1(U::Sin, angle, et.clone());
        let rcos = l.a(A::MulF, a[0], cos);
        let rsin = l.a(A::MulF, a[1], sin);
        let rc = l.a(A::AddF, rcos, rsin);
        let icos = l.a(A::MulF, a[1], cos);
        let isin = l.a(A::MulF, a[0], sin);
        let ic = l.a(A::SubF, icos, isin);
        let r = l.a(A::AddF, sr, rc);
        let i = l.a(A::AddF, si, ic);
        vec![r, i]
    });
    let r: Vec<ValueId> = l.ssa().results(g).to_vec();
    l.finish(op, &r);
    true
}

/// Whether a resize is bilinear (`None`: neither it nor nearest neighbor)
fn bilinear<'a, O: TosaLinalgRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<bool> {
    let Some(Attribute::Extended { ext, .. }) = prop(ssa, op, "mode") else { return None };
    match ext.body.as_deref()? {
        m if m.contains("BILINEAR") => Some(true),
        m if m.contains("NEAREST_NEIGHBOR") => Some(false),
        _ => None,
    }
}

/// A resize of a 1x1 image to 1x1 as a collapse, a generic and an expansion
fn resize_unary<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let input = ssa.operand(op, 0);
    let (it, rt) = (l.ty(input), l.ty(ssa.result(op, 0)));
    let (id, rd) = (it.dims().unwrap_or_default(), rt.dims().unwrap_or_default());
    if id.len() != 4 || rd.len() != 4 || id[1] != 1 || id[2] != 1 || rd[1] != 1 || rd[2] != 1 {
        return false;
    }
    let Some(bilinear) = bilinear(ssa, op) else { return false };
    if it == rt {
        l.rw.replace_op(op, &[input]);
        return true;
    }
    let sv = ssa.operand(op, 1);
    let Some(scale) = l.shape_of(sv) else { return false };
    if scale.len() < 3 {
        return false;
    }
    let reassoc = [vec![0], vec![1, 2, 3]];
    let (ie, re) = (elem(&it), elem(&rt));
    let ct = Type::tensor(&[id[0], id[3]], ie.clone());
    let collapse = l.collapse(input, &reassoc, ct);
    let dyn_dims = l.dyn_dims_where(input, |i, d| d == Dim::DYNAMIC && (i == 0 || i == 3));
    let gt = Type::tensor(&[id[0], id[3]], re.clone());
    let empty = l.empty_of(&dyn_dims, gt.clone());
    let id2 = AffineMap::identity(2);
    let g = l.generic(op, core::slice::from_ref(&gt), &[collapse], &[empty], &[id2.clone(), id2], &[true, true], |l, a| {
        let mut v = a[0];
        if ie != re {
            v = l.cv(C::ExtSI, v, re.clone());
            for s in [scale[0], scale[2]] {
                if bilinear && s != 0 {
                    let c = l.c32(s);
                    v = l.a(A::MulI, v, c);
                }
            }
        }
        vec![v]
    });
    let gr = l.result_of(g, 0);
    let v = l.expand_to(rt, gr, &reassoc);
    l.finish(op, &[v]);
    true
}

/// A resize along a unit dim as a resize without it and a broadcasting generic
fn resize_broadcast<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let input = ssa.operand(op, 0);
    let (it, rt) = (l.ty(input), l.ty(ssa.result(op, 0)));
    if it.shape().is_none() || rt.shape().is_none() {
        return false;
    }
    let (id, rd) = (it.dims().unwrap_or_default(), rt.dims().unwrap_or_default());
    if id.len() != 4 || rd.len() != 4 {
        return false;
    }
    let (batch, channels, ih, iw, oh, ow) = (id[0], id[3], id[1], id[2], rd[1], rd[2]);
    if (ih != 1 || oh == 1) && (iw != 1 || ow == 1) {
        return false;
    }
    let re = elem(&rt);
    let rshape = [batch, if ih == 1 { 1 } else { oh }, if iw == 1 { 1 } else { ow }, channels];
    // upstream remakes the resize with the narrower result: here a clone of it, retyped
    let mut m = Mapping::default();
    let made = l.rw.clone_op(op, &mut m);
    let resize = l.result_of(made, 0);
    let narrow = Type::tensor(&rshape, re.clone());
    l.rw.modify(made, |s| s.set_value_type(resize, narrow));
    let mut reassoc = vec![vec![0], vec![1]];
    if ih != 1 {
        reassoc.push(Vec::new());
    }
    if let Some(g) = reassoc.last_mut() {
        g.push(2);
    }
    if iw != 1 {
        reassoc.push(Vec::new());
    }
    if let Some(g) = reassoc.last_mut() {
        g.push(3);
    }
    let mut cshape = vec![batch];
    let mut in_dims = vec![0];
    if ih != 1 {
        cshape.push(oh);
        in_dims.push(1);
    }
    if iw != 1 {
        cshape.push(ow);
        in_dims.push(2);
    }
    cshape.push(channels);
    in_dims.push(3);
    let collapse = l.collapse(resize, &reassoc, Type::tensor(&cshape, re));
    let dyn_dims = l.dyn_dims_where(input, |i, d| d == Dim::DYNAMIC && (i == 0 || i == 3));
    let empty = l.empty_of(&dyn_dims, rt.clone());
    let maps = [dims_map(4, &in_dims), AffineMap::identity(4)];
    let g = l.generic(op, core::slice::from_ref(&rt), &[collapse], &[empty], &maps, &[true; 4], |_, a| vec![a[0]]);
    let r = l.result_of(g, 0);
    l.finish(op, &[r]);
    true
}

/// `index * scale_d + offset` split into the index and the fraction scaled by `scale_n`
#[allow(clippy::too_many_arguments)]
fn index_delta<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, v: ValueId, sn: ValueId, sd: ValueId, off: ValueId, size: i64, fp: bool, re: &Type<'a>, zero: ValueId, zero_fp: ValueId) -> (ValueId, ValueId) {
    if size == 1 {
        return (zero, if fp { zero_fp } else { zero });
    }
    let m = l.a(A::MulI, v, sd);
    let val = l.a(A::AddI, m, off);
    let index = l.a(A::FloorDivSI, val, sn);
    let scaled = l.a(A::MulI, index, sn);
    let r = l.a(A::SubI, val, scaled);
    if !fp {
        return (index, r);
    }
    let rf = l.cv(C::SIToFP, r, re.clone());
    let sf = l.cv(C::UIToFP, sn, re.clone());
    (index, l.a(A::DivF, rf, sf))
}

/// The nearest index of `v` (and its fraction `dv` of `s`), clamped to `[0, max]`
#[allow(clippy::too_many_arguments)]
fn nearest<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, v: ValueId, dv: ValueId, s: ValueId, max: ValueId, size: i64, fp: bool, re: &Type<'a>, zero: ValueId, one: ValueId) -> ValueId {
    if size == 1 {
        return l.cidx(0);
    }
    let pred = if fp {
        let h = l.cfloat(0.5, re);
        l.cmpf(3, dv, h)
    } else {
        let dd = l.a(A::ShLI, dv, one);
        l.cmpi(5, dd, s)
    };
    let off = l.select(pred, one, zero, Type::int(32));
    let v = l.a(A::AddI, v, off);
    let v = l.clamp_int(v, zero, max, false);
    l.cv(C::IndexCast, v, Type::Index)
}

fn clamped_pair<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, v: ValueId, zero: ValueId, one: ValueId, max: ValueId) -> (ValueId, ValueId) {
    let v1 = l.a(A::AddI, v, one);
    let v0 = l.clamp_int(v, zero, max, false);
    let v1 = l.clamp_int(v1, zero, max, false);
    (l.cv(C::IndexCast, v0, Type::Index), l.cv(C::IndexCast, v1, Type::Index))
}

fn lerp_f<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, a: ValueId, b: ValueId, d: ValueId, size: i64, one: ValueId) -> ValueId {
    if size == 1 {
        return a;
    }
    let omd = l.a(A::SubF, one, d);
    let m0 = l.a(A::MulF, a, omd);
    let m1 = l.a(A::MulF, b, d);
    l.a(A::AddF, m0, m1)
}

fn lerp_i<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, a: ValueId, b: ValueId, w1: ValueId, s: ValueId, size: i64) -> ValueId {
    if size == 1 {
        return l.a(A::MulI, a, s);
    }
    let w0 = l.a(A::SubI, s, w1);
    let m0 = l.a(A::MulI, a, w0);
    let m1 = l.a(A::MulI, b, w1);
    l.a(A::AddI, m0, m1)
}

/// `GenericResizeConverter`: a resize as a generic computing each output from the input
fn resize<'a, O: TosaLinalgRegistry<'a>>(l: &mut L<'_, '_, 'a, O>, op: OpId) -> bool {
    let ssa = l.ssa();
    let ops: Vec<ValueId> = ssa.operands(op).to_vec();
    let input = ops[0];
    let out = ssa.result(op, 0);
    let (it, rt) = (l.ty(input), l.ty(out));
    let re = elem(&rt);
    let fp = matches!(re, Type::Float(_));
    let id = it.dims().unwrap_or_default();
    if id.len() != 4 {
        return false;
    }
    let (ih, iw) = (id[1], id[2]);
    let Some(bilinear) = bilinear(ssa, op) else { return false };
    let (Some(scale), Some(offset), Some(_border)) = (l.shape_of(ops[1]), l.shape_of(ops[2]), l.shape_of(ops[3])) else { return false };
    if scale.len() < 4 || offset.len() < 2 {
        return false;
    }
    let Some(dyn_dims) = l.dynamic_batch(&[input, out]) else { return false };
    let empty = l.empty_of(&dyn_dims, rt.clone());
    let ie = elem(&it);
    let g = l.generic(op, core::slice::from_ref(&rt), &[], &[empty], &[AffineMap::identity(4)], &[true; 4], |l, _| {
        let i32t = Type::int(32);
        let [batch, y, x, channel] = [0, 1, 2, 3].map(|d| l.index(d));
        let zero = l.c32(0);
        let zero_fp = l.cfloat(0.0, &re);
        let hmax = l.c32(ih - 1);
        let wmax = l.c32(iw - 1);
        let in_y = l.cv(C::IndexCast, y, i32t.clone());
        let in_x = l.cv(C::IndexCast, x, i32t);
        let [ysn, ysd, xsn, xsd] = [0, 1, 2, 3].map(|i| l.c32(scale[i]));
        let [yo, xo] = [0, 1].map(|i| l.c32(offset[i]));
        let (iy, dy) = index_delta(l, in_y, ysn, ysd, yo, ih, fp, &re, zero, zero_fp);
        let (ix, dx) = index_delta(l, in_x, xsn, xsd, xo, iw, fp, &re, zero, zero_fp);
        let one = l.c32(1);
        if !bilinear {
            let iy = nearest(l, iy, dy, ysn, hmax, ih, fp, &re, zero, one);
            let ix = nearest(l, ix, dx, xsn, wmax, iw, fp, &re, zero, one);
            return vec![l.extract(input, vec![batch, iy, ix, channel])];
        }
        let (y0, y1) = clamped_pair(l, iy, zero, one, hmax);
        let (x0, x1) = clamped_pair(l, ix, zero, one, wmax);
        let mut v = [(y0, x0), (y0, x1), (y1, x0), (y1, x1)].map(|(yy, xx)| l.extract(input, vec![batch, yy, xx, channel]));
        if fp {
            let onef = l.cfloat(1.0, &re);
            let top = lerp_f(l, v[0], v[1], dx, iw, onef);
            let bottom = lerp_f(l, v[2], v[3], dx, iw, onef);
            return vec![lerp_f(l, top, bottom, dy, ih, onef)];
        }
        if ie != re {
            for x in v.iter_mut() {
                *x = l.cv(C::ExtSI, *x, re.clone());
            }
        }
        let (mut dx, mut dy) = (dx, dy);
        if width(&re) > width(&l.ty(dx)) {
            dx = l.cv(C::ExtSI, dx, re.clone());
            dy = l.cv(C::ExtSI, dy, re.clone());
        }
        let (mut ysn, mut xsn) = (ysn, xsn);
        if width(&re) > 32 {
            ysn = l.cv(C::ExtSI, ysn, re.clone());
            xsn = l.cv(C::ExtSI, xsn, re.clone());
        }
        let top = lerp_i(l, v[0], v[1], dx, xsn, iw);
        let bottom = lerp_i(l, v[2], v[3], dx, xsn, iw);
        vec![lerp_i(l, top, bottom, dy, ysn, ih)]
    });
    let r = l.result_of(g, 0);
    l.finish(op, &[r]);
    true
}

/// Which lowering a pattern is
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pointwise(Pointwise),
    Reduce(Reduce),
    Reverse,
    Tile,
    ArgMax,
    Gather,
    Table,
    Rescale,
    Rfft2d,
    Fft2d,
    ResizeUnary,
    ResizeBroadcast,
    Resize,
    Identity,
}

/// A lowering, as a type
pub trait Lowering {
    const KIND: Kind;
    const NAME: &'static str;
    const BENEFIT: u16 = 1;
}

macro_rules! lowering {
    ($($t:ident, $k:expr;)*) => {$(
        #[doc = concat!("`", stringify!($t), "`")]
        pub struct $t;

        impl Lowering for $t {
            const KIND: Kind = $k;
            const NAME: &'static str = stringify!($t);
        }
    )*};
}

lowering! {
    PointwiseAdd, Kind::Pointwise(Pointwise::Add);
    PointwiseSub, Kind::Pointwise(Pointwise::Sub);
    PointwiseMul, Kind::Pointwise(Pointwise::Mul);
    PointwiseIntdiv, Kind::Pointwise(Pointwise::Intdiv);
    PointwiseNegate, Kind::Pointwise(Pointwise::Negate);
    PointwisePow, Kind::Pointwise(Pointwise::Pow);
    PointwiseReciprocal, Kind::Pointwise(Pointwise::Reciprocal);
    PointwiseRsqrt, Kind::Pointwise(Pointwise::Rsqrt);
    PointwiseLog, Kind::Pointwise(Pointwise::Log);
    PointwiseExp, Kind::Pointwise(Pointwise::Exp);
    PointwiseAbs, Kind::Pointwise(Pointwise::Abs);
    PointwiseSin, Kind::Pointwise(Pointwise::Sin);
    PointwiseCos, Kind::Pointwise(Pointwise::Cos);
    PointwiseTanh, Kind::Pointwise(Pointwise::Tanh);
    PointwiseErf, Kind::Pointwise(Pointwise::Erf);
    PointwiseBitwiseAnd, Kind::Pointwise(Pointwise::BitwiseAnd);
    PointwiseBitwiseOr, Kind::Pointwise(Pointwise::BitwiseOr);
    PointwiseBitwiseNot, Kind::Pointwise(Pointwise::BitwiseNot);
    PointwiseBitwiseXor, Kind::Pointwise(Pointwise::BitwiseXor);
    PointwiseLogicalAnd, Kind::Pointwise(Pointwise::LogicalAnd);
    PointwiseLogicalNot, Kind::Pointwise(Pointwise::LogicalNot);
    PointwiseLogicalOr, Kind::Pointwise(Pointwise::LogicalOr);
    PointwiseLogicalXor, Kind::Pointwise(Pointwise::LogicalXor);
    PointwiseCast, Kind::Pointwise(Pointwise::Cast);
    PointwiseLogicalLeftShift, Kind::Pointwise(Pointwise::LogicalLeftShift);
    PointwiseLogicalRightShift, Kind::Pointwise(Pointwise::LogicalRightShift);
    PointwiseArithmeticRightShift, Kind::Pointwise(Pointwise::ArithmeticRightShift);
    PointwiseClz, Kind::Pointwise(Pointwise::Clz);
    PointwiseSelect, Kind::Pointwise(Pointwise::Select);
    PointwiseGreater, Kind::Pointwise(Pointwise::Greater);
    PointwiseGreaterEqual, Kind::Pointwise(Pointwise::GreaterEqual);
    PointwiseEqual, Kind::Pointwise(Pointwise::Equal);
    PointwiseMaximum, Kind::Pointwise(Pointwise::Maximum);
    PointwiseMinimum, Kind::Pointwise(Pointwise::Minimum);
    PointwiseCeil, Kind::Pointwise(Pointwise::Ceil);
    PointwiseFloor, Kind::Pointwise(Pointwise::Floor);
    PointwiseClamp, Kind::Pointwise(Pointwise::Clamp);
    PointwiseSigmoid, Kind::Pointwise(Pointwise::Sigmoid);
    ReduceAll, Kind::Reduce(Reduce::All);
    ReduceAny, Kind::Reduce(Reduce::Any);
    ReduceMin, Kind::Reduce(Reduce::Min);
    ReduceMax, Kind::Reduce(Reduce::Max);
    ReduceSum, Kind::Reduce(Reduce::Sum);
    ReduceProduct, Kind::Reduce(Reduce::Product);
    ReverseConverter, Kind::Reverse;
    TileConverter, Kind::Tile;
    ArgMaxConverter, Kind::ArgMax;
    GatherConverter, Kind::Gather;
    TableConverter, Kind::Table;
    RescaleConverter, Kind::Rescale;
    RFFT2dConverter, Kind::Rfft2d;
    FFT2dConverter, Kind::Fft2d;
    GenericResizeConverter, Kind::Resize;
    IdentityConverter, Kind::Identity;
}

/// `MaterializeResizeBroadcast` (benefit 300)
pub struct MaterializeResizeBroadcast;

impl Lowering for MaterializeResizeBroadcast {
    const KIND: Kind = Kind::ResizeBroadcast;
    const NAME: &'static str = "MaterializeResizeBroadcast";
    const BENEFIT: u16 = 300;
}

/// `ResizeUnaryConverter` (benefit 200)
pub struct ResizeUnaryConverter;

impl Lowering for ResizeUnaryConverter {
    const KIND: Kind = Kind::ResizeUnary;
    const NAME: &'static str = "ResizeUnaryConverter";
    const BENEFIT: u16 = 200;
}

/// Whether `op` is what lowering `kind` is for
fn is_for<'a, O: TosaLinalgRegistry<'a>>(kind: Kind, op: &O) -> bool {
    match kind {
        Kind::Pointwise(p) => match p {
            Pointwise::Add => Contains::<tosa::AddOp<'a>>::as_op(op).is_some(),
            Pointwise::Sub => Contains::<tosa::SubOp<'a>>::as_op(op).is_some(),
            Pointwise::Mul => Contains::<tosa::MulOp<'a>>::as_op(op).is_some(),
            Pointwise::Intdiv => Contains::<tosa::IntDivOp<'a>>::as_op(op).is_some(),
            Pointwise::Negate => Contains::<tosa::NegateOp<'a>>::as_op(op).is_some(),
            Pointwise::Pow => Contains::<tosa::PowOp<'a>>::as_op(op).is_some(),
            Pointwise::Reciprocal => Contains::<tosa::ReciprocalOp<'a>>::as_op(op).is_some(),
            Pointwise::Rsqrt => Contains::<tosa::RsqrtOp<'a>>::as_op(op).is_some(),
            Pointwise::Log => Contains::<tosa::LogOp<'a>>::as_op(op).is_some(),
            Pointwise::Exp => Contains::<tosa::ExpOp<'a>>::as_op(op).is_some(),
            Pointwise::Abs => Contains::<tosa::AbsOp<'a>>::as_op(op).is_some(),
            Pointwise::Sin => Contains::<tosa::SinOp<'a>>::as_op(op).is_some(),
            Pointwise::Cos => Contains::<tosa::CosOp<'a>>::as_op(op).is_some(),
            Pointwise::Tanh => Contains::<tosa::TanhOp<'a>>::as_op(op).is_some(),
            Pointwise::Erf => Contains::<tosa::ErfOp<'a>>::as_op(op).is_some(),
            Pointwise::BitwiseAnd => Contains::<tosa::BitwiseAndOp<'a>>::as_op(op).is_some(),
            Pointwise::BitwiseOr => Contains::<tosa::BitwiseOrOp<'a>>::as_op(op).is_some(),
            Pointwise::BitwiseNot => Contains::<tosa::BitwiseNotOp<'a>>::as_op(op).is_some(),
            Pointwise::BitwiseXor => Contains::<tosa::BitwiseXorOp<'a>>::as_op(op).is_some(),
            Pointwise::LogicalAnd => Contains::<tosa::LogicalAndOp<'a>>::as_op(op).is_some(),
            Pointwise::LogicalNot => Contains::<tosa::LogicalNotOp<'a>>::as_op(op).is_some(),
            Pointwise::LogicalOr => Contains::<tosa::LogicalOrOp<'a>>::as_op(op).is_some(),
            Pointwise::LogicalXor => Contains::<tosa::LogicalXorOp<'a>>::as_op(op).is_some(),
            Pointwise::Cast => Contains::<tosa::CastOp<'a>>::as_op(op).is_some(),
            Pointwise::LogicalLeftShift => Contains::<tosa::LogicalLeftShiftOp<'a>>::as_op(op).is_some(),
            Pointwise::LogicalRightShift => Contains::<tosa::LogicalRightShiftOp<'a>>::as_op(op).is_some(),
            Pointwise::ArithmeticRightShift => Contains::<tosa::ArithmeticRightShiftOp<'a>>::as_op(op).is_some(),
            Pointwise::Clz => Contains::<tosa::ClzOp<'a>>::as_op(op).is_some(),
            Pointwise::Select => Contains::<tosa::SelectOp<'a>>::as_op(op).is_some(),
            Pointwise::Greater => Contains::<tosa::GreaterOp<'a>>::as_op(op).is_some(),
            Pointwise::GreaterEqual => Contains::<tosa::GreaterEqualOp<'a>>::as_op(op).is_some(),
            Pointwise::Equal => Contains::<tosa::EqualOp<'a>>::as_op(op).is_some(),
            Pointwise::Maximum => Contains::<tosa::MaximumOp<'a>>::as_op(op).is_some(),
            Pointwise::Minimum => Contains::<tosa::MinimumOp<'a>>::as_op(op).is_some(),
            Pointwise::Ceil => Contains::<tosa::CeilOp<'a>>::as_op(op).is_some(),
            Pointwise::Floor => Contains::<tosa::FloorOp<'a>>::as_op(op).is_some(),
            Pointwise::Clamp => Contains::<tosa::ClampOp<'a>>::as_op(op).is_some(),
            Pointwise::Sigmoid => Contains::<tosa::SigmoidOp<'a>>::as_op(op).is_some(),
        },
        Kind::Reduce(r) => match r {
            Reduce::All => Contains::<tosa::ReduceAllOp<'a>>::as_op(op).is_some(),
            Reduce::Any => Contains::<tosa::ReduceAnyOp<'a>>::as_op(op).is_some(),
            Reduce::Min => Contains::<tosa::ReduceMinOp<'a>>::as_op(op).is_some(),
            Reduce::Max => Contains::<tosa::ReduceMaxOp<'a>>::as_op(op).is_some(),
            Reduce::Sum => Contains::<tosa::ReduceSumOp<'a>>::as_op(op).is_some(),
            Reduce::Product => Contains::<tosa::ReduceProductOp<'a>>::as_op(op).is_some(),
            Reduce::ArgMax => Contains::<tosa::ArgMaxOp<'a>>::as_op(op).is_some(),
        },
        Kind::Reverse => Contains::<tosa::ReverseOp<'a>>::as_op(op).is_some(),
        Kind::Tile => Contains::<tosa::TileOp<'a>>::as_op(op).is_some(),
        Kind::ArgMax => Contains::<tosa::ArgMaxOp<'a>>::as_op(op).is_some(),
        Kind::Gather => Contains::<tosa::GatherOp<'a>>::as_op(op).is_some(),
        Kind::Table => Contains::<tosa::TableOp<'a>>::as_op(op).is_some(),
        Kind::Rescale => Contains::<tosa::RescaleOp<'a>>::as_op(op).is_some(),
        Kind::Rfft2d => Contains::<tosa::RFFT2dOp<'a>>::as_op(op).is_some(),
        Kind::Fft2d => Contains::<tosa::FFT2dOp<'a>>::as_op(op).is_some(),
        Kind::ResizeUnary | Kind::ResizeBroadcast | Kind::Resize => Contains::<tosa::ResizeOp<'a>>::as_op(op).is_some(),
        Kind::Identity => Contains::<tosa::IdentityOp<'a>>::as_op(op).is_some(),
    }
}

/// The pattern of lowering `K`
pub struct ToLinalg<K>(core::marker::PhantomData<K>);

impl<'a, O: TosaLinalgRegistry<'a>, K: Lowering> Pattern<'a, O> for ToLinalg<K> {
    const NAME: &'static str = K::NAME;
    const BENEFIT: u16 = K::BENEFIT;

    fn matches(op: &O) -> bool {
        is_for(K::KIND, op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let l = &mut L { rw };
        match K::KIND {
            Kind::Pointwise(p) => pointwise(l, op, p),
            Kind::Reduce(r) => reduce(l, op, r),
            Kind::Reverse => reverse(l, op),
            Kind::Tile => tile(l, op),
            Kind::ArgMax => argmax(l, op),
            Kind::Gather => gather(l, op),
            Kind::Table => table(l, op),
            Kind::Rescale => rescale(l, op),
            Kind::Rfft2d => fft(l, op, true),
            Kind::Fft2d => fft(l, op, false),
            Kind::ResizeUnary => resize_unary(l, op),
            Kind::ResizeBroadcast => resize_broadcast(l, op),
            Kind::Resize => resize(l, op),
            Kind::Identity => {
                let ops: Vec<ValueId> = l.ssa().operands(op).to_vec();
                l.rw.replace_op(op, &ops);
                true
            }
        }
    }
}

type P<K> = ToLinalg<K>;

/// The patterns of `tosa-to-linalg`
type Patterns = (P<PointwiseAdd>, (P<PointwiseSub>, (P<PointwiseMul>, (P<PointwiseIntdiv>, (P<PointwiseNegate>, (P<PointwisePow>, (P<PointwiseReciprocal>, (P<PointwiseRsqrt>, (P<PointwiseLog>, (P<PointwiseExp>, (P<PointwiseAbs>, (P<PointwiseSin>, (P<PointwiseCos>, (P<PointwiseTanh>, (P<PointwiseErf>, (P<PointwiseBitwiseAnd>, (P<PointwiseBitwiseOr>, (P<PointwiseBitwiseNot>, (P<PointwiseBitwiseXor>, (P<PointwiseLogicalAnd>, (P<PointwiseLogicalNot>, (P<PointwiseLogicalOr>, (P<PointwiseLogicalXor>, (P<PointwiseCast>, (P<PointwiseLogicalLeftShift>, (P<PointwiseLogicalRightShift>, (P<PointwiseArithmeticRightShift>, (P<PointwiseClz>, (P<PointwiseSelect>, (P<PointwiseGreater>, (P<PointwiseGreaterEqual>, (P<PointwiseEqual>, (P<PointwiseMaximum>, (P<PointwiseMinimum>, (P<PointwiseCeil>, (P<PointwiseFloor>, (P<PointwiseClamp>, (P<PointwiseSigmoid>, Rest))))))))))))))))))))))))))))))))))))));

type Rest = (P<ReduceAll>, (P<ReduceAny>, (P<ReduceMin>, (P<ReduceMax>, (P<ReduceSum>, (P<ReduceProduct>, (P<ReverseConverter>, (P<TileConverter>, (P<ArgMaxConverter>, (P<GatherConverter>, (P<TableConverter>, (P<RescaleConverter>, (P<RFFT2dConverter>, (P<FFT2dConverter>, (P<MaterializeResizeBroadcast>, (P<ResizeUnaryConverter>, (P<GenericResizeConverter>, (P<IdentityConverter>, ()))))))))))))))))));

/// The tosa ops `tosa-to-linalg` leaves (to tosa-to-arith and tosa-to-tensor)
type Legal<'a> = (IsOp<tosa::ApplyScaleOp<'a>>, (IsOp<tosa::ConstOp<'a>>, (IsOp<tosa::ConstShapeOp<'a>>, (IsOp<tosa::ConcatOp<'a>>, (IsOp<tosa::SliceOp<'a>>, (IsOp<tosa::ReshapeOp<'a>>, (IsOp<tosa::PadOp<'a>>, ())))))));

/// `tosa-to-linalg`, on a `func.func`: TOSA illegal but for the ops of `Legal` (a full
/// conversion upstream, other dialects' ops legal)
pub struct TosaToLinalg;

impl<'a, O: TosaLinalgRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToLinalg {
    const NAME: &'static str = "tosa-to-linalg";
    const ANCHOR: Option<&'static str> = Some("func.func");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, Patterns> = Selection::all();
        apply_partial_conversion::<O, _, (), (Except<InDialect<tosa::TosaDialect<'a>>, Legal<'a>>, ())>(ssa, op, &patterns)
    }
}
