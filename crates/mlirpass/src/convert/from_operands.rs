//! How the conversions' shared lowerings make their target ops: each op struct a `#[map]` lowers
//! to has a [`MapTarget`] ([`MapTo::TARGET`]) making it from the converted operands and one result
//! type.

use alloc::boxed::Box;

use crate::{Body, ValueId};
use mlirformat::{Op, Type};

/// An op made from `operands` and the result type `ty`
pub type Make<'a> = fn(&Body<'a>, &[ValueId], Type<'a>) -> Box<dyn Op<'a> + 'a>;

/// An op made from a comparison predicate (as its case number), two operands and the result type
pub type MakeCompare<'a> = fn(&Body<'a>, i64, ValueId, ValueId, Type<'a>) -> Box<dyn Op<'a> + 'a>;

/// How a lowering makes one op struct
#[derive(Clone, Copy)]
pub struct MapTarget<'a> {
    /// From the converted operands and the result type
    pub make: Make<'a>,
    /// Whether it reads its integer operands as unsigned
    pub unsigned: bool,
    /// From a comparison predicate, for the comparisons
    pub compare: Option<MakeCompare<'a>>,
}

impl<'a> MapTarget<'a> {
    /// The op made from `operands` and the result type `ty`
    pub fn make(&self, body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Box<dyn Op<'a> + 'a> {
        (self.make)(body, operands, ty)
    }

    /// The comparison of `lhs` and `rhs` by `predicate`
    pub fn compare(&self, body: &Body<'a>, predicate: i64, lhs: ValueId, rhs: ValueId, ty: Type<'a>) -> Box<dyn Op<'a> + 'a> {
        (self.compare.expect("a comparison target"))(body, predicate, lhs, rhs, ty)
    }

    fn unmade(_: &Body<'a>, _: &[ValueId], _: Type<'a>) -> Box<dyn Op<'a> + 'a> {
        unreachable!("a comparison target is made by `compare`")
    }
}

/// An op struct a lowering makes: how
pub trait MapTo<'a> {
    const TARGET: MapTarget<'a>;
}

/// The [`MapTarget`] of the op struct `$op` (`spirv::IAddOp`)
#[macro_export]
macro_rules! map_target {
    ($($op:ident)::+) => {
        <$($op)::+<'_> as $crate::convert::from_operands::MapTo<'_>>::TARGET
    };
}

impl<'a> MapTo<'a> for mlirformat::arith::AddF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::AddI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::AndI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::Bitcast<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { input: operands[0], in_ty: body[operands[0]].ty.clone(), out: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::DivF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::ExtUI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { input: operands[0], in_ty: body[operands[0]].ty.clone(), out: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::FPToSI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { input: operands[0], in_ty: body[operands[0]].ty.clone(), out: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::FPToUI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { input: operands[0], in_ty: body[operands[0]].ty.clone(), out: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MaxNumF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MaxSI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MaxUI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MinNumF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MinSI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MinUI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MulF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::MulI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::NegF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::OrI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::SIToFP<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { input: operands[0], in_ty: body[operands[0]].ty.clone(), out: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::Select<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { condition: operands[0], true_value: operands[1], false_value: operands[2], condition_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::ShLI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::ShRSI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::ShRUI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::SubF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::SubI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::TruncF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { input: operands[0], in_ty: body[operands[0]].ty.clone(), out: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::UIToFP<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { input: operands[0], in_ty: body[operands[0]].ty.clone(), out: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::XOrI<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::builtin::UnrealizedConversionCast<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { inputs: operands[0..].to_vec(), input_types: body.types(&operands[0..]), outputs: alloc::vec![ty], ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::complex::AddOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::complex::EqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::complex::NegOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { complex: operands[0], ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::AddOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::AddressOfOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { reference: operands[0], reference_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::BitwiseAndOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::BitwiseLeftShiftOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::BitwiseOrOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::BitwiseRightShiftOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::BitwiseXorOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::CastOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { source: operands[0], source_ty: body[operands[0]].ty.clone(), dest: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::ConditionalOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { condition: operands[0], true_value: operands[1], false_value: operands[2], condition_ty: Type::I1, result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::DivOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand0: operands[0], operand1: operands[1], operand0_ty: body[operands[0]].ty.clone(), operand1_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::LoadOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::LogicalAndOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::LogicalOrOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::MulOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand0: operands[0], operand1: operands[1], operand0_ty: body[operands[0]].ty.clone(), operand1_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::RemOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand0: operands[0], operand1: operands[1], operand0_ty: body[operands[0]].ty.clone(), operand1_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::SubOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], lhs_ty: body[operands[0]].ty.clone(), rhs_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::SubscriptOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { value: operands[0], indices: operands[1..].to_vec(), value_ty: body[operands[0]].ty.clone(), indices_ty: body.types(&operands[1..]), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::emitc::UnaryMinusOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::gpu::SubgroupMmaConstantMatrixOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { value: operands[0], value_ty: body[operands[0]].ty.clone(), res: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::math::AbsF<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::math::CeilOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::math::FloorOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::math::FmaOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { a: operands[0], b: operands[1], c: operands[2], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::math::RoundEvenOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::math::SqrtOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::AccessChainOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { base_ptr: operands[0], indices: operands[1..].to_vec(), base_ptr_ty: body[operands[0]].ty.clone(), indices_ty: body.types(&operands[1..]), component_ptr: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::BitCountOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::BitcastOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::BitwiseAndOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::BitwiseOrOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::BitwiseXorOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLAcosOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLAcoshOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLAsinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLAsinhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLAtan2Op<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLAtanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLAtanhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLCbrtOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLCeilOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLClzOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLCosOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLCoshOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLErfOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLErfcOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLExp2Op<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLExpOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLFAbsOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLFMaxOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLFMinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLFloorOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLFmaOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { x: operands[0], y: operands[1], z: operands[2], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLLog10Op<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLLog2Op<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLLogOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLPowOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLRintOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLRoundOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLRsqrtOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLSAbsOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLSMaxOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLSMinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLSinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLSinhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLSqrtOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLTanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLTanhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLTruncOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLUMaxOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CLUMinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::CompositeConstructOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { constituents: operands[0..].to_vec(), constituents_ty: body.types(&operands[0..]), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ConvertFToSOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ConvertFToUOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ConvertSToFOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ConvertUToFOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FAddOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FConvertOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FDivOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FMulOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FNegateOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FOrdEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FOrdGreaterThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FOrdGreaterThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FOrdLessThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FOrdLessThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FOrdNotEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FRemOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FSubOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FUnordEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FUnordGreaterThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FUnordGreaterThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FUnordLessThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FUnordLessThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::FUnordNotEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLAcosOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLAcoshOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLAsinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLAsinhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLAtan2Op<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLAtanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLAtanhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLCeilOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLCosOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLCoshOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLExp2Op<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLExpOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFAbsOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFClampOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_body, operands, ty| Box::new(Self { x: operands[0], y: operands[1], z: operands[2], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFMaxOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFMinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFindILsbOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFindUMsbOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFloorOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLFmaOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_body, operands, ty| Box::new(Self { x: operands[0], y: operands[1], z: operands[2], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLInverseSqrtOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLLog2Op<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLLogOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLNMaxOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLNMinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLPowOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLRoundEvenOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLSAbsOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLSMaxOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLSMinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLSinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLSinhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLSqrtOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLTanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLTanhOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLTruncOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLUMaxOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::GLUMinOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { lhs: operands[0], rhs: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IAddCarryOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), operand2_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IAddOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IMulOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::INotEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ISubBorrowOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), operand2_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ISubOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IsFiniteOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IsInfOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IsNanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::IsNormalOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::LogicalAndOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::LogicalEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::LogicalNotEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::LogicalOrOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::NotOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand: operands[0], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::OrderedOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SConvertOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SDivOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SGreaterThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SGreaterThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SLessThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SLessThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SMulExtendedOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), operand2_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SRemOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::SelectOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { condition: operands[0], true_value: operands[1], false_value: operands[2], condition_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ShiftLeftLogicalOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand2_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ShiftRightArithmeticOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand2_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ShiftRightLogicalOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand2_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::UConvertOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand: operands[0], operand_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::UDivOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::UGreaterThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::UGreaterThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ULessThanEqualOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::ULessThanOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::UModOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |_, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], result: ty, ..Default::default() }), unsigned: true, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::UMulExtendedOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), operand2_ty: body[operands[1]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::spirv::UnorderedOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { operand1: operands[0], operand2: operands[1], operand1_ty: body[operands[0]].ty.clone(), result: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::vector::FromElementsOp<'a> {
    const TARGET: MapTarget<'a> = MapTarget { make: |body, operands, ty| Box::new(Self { elements: operands[0..].to_vec(), elements_ty: body.types(&operands[0..]), dest: ty, ..Default::default() }), unsigned: false, compare: None };
}

impl<'a> MapTo<'a> for mlirformat::arith::CmpI<'a> {
    const TARGET: MapTarget<'a> = MapTarget {
        make: MapTarget::unmade,
        unsigned: false,
        compare: Some(|body, predicate, lhs, rhs, ty| {
            let p = mlirformat::arith::CmpIPredicate::try_from(predicate).expect("an arith.cmpi predicate");
            Box::new(Self { predicate: p, lhs, rhs, ty: body[lhs].ty.clone(), result: ty, ..Default::default() })
        }),
    };
}

impl<'a> MapTo<'a> for mlirformat::arith::CmpF<'a> {
    const TARGET: MapTarget<'a> = MapTarget {
        make: MapTarget::unmade,
        unsigned: false,
        compare: Some(|body, predicate, lhs, rhs, ty| {
            let p = mlirformat::arith::CmpFPredicate::try_from(predicate).expect("an arith.cmpf predicate");
            Box::new(Self { predicate: p, lhs, rhs, ty: body[lhs].ty.clone(), result: ty, ..Default::default() })
        }),
    };
}
