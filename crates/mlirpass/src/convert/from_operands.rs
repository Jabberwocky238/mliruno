//! The interface the conversions' shared lowerings make their target ops by: each op struct a
//! `#[map]` lowers to says how it is made from the converted operands and one result type.

use crate::{Body, ValueId};
use mlirformat::{Op, Type};

/// An op struct made from `operands` and the result type `ty`
pub trait FromOperands<'a>: Op<'a> + Sized {
    /// Whether it reads its integer operands as unsigned
    const UNSIGNED: bool = false;

    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self;
}

/// An op struct made from a comparison predicate (as its case number), two operands and the
/// result type `ty`
pub trait FromCompare<'a>: Op<'a> + Sized {
    fn from_compare(body: &Body<'a>, predicate: i64, lhs: ValueId, rhs: ValueId, ty: Type<'a>) -> Self;
}

// impls: generated below

impl<'a> FromOperands<'a> for mlirformat::arith::AddF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::AddI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::AndI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::Bitcast<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::DivF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::ExtUI<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], false, body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::FPToSI<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::FPToUI<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MaxNumF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MaxSI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MaxUI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MinNumF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MinSI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MinUI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MulF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::MulI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::NegF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::OrI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::SIToFP<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::Select<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], operands[2], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::ShLI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::ShRSI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], false, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::ShRUI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], false, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::SubF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::SubI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::TruncF<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, None, body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::UIToFP<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], false, body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::arith::XOrI<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::builtin::UnrealizedConversionCast<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0..].to_vec(), body.types(&operands[0..]), alloc::vec![ty])
    }
}

impl<'a> FromOperands<'a> for mlirformat::complex::AddOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::complex::EqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::complex::NegOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::AddOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::AddressOfOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::BitwiseAndOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::BitwiseLeftShiftOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::BitwiseOrOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::BitwiseRightShiftOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::BitwiseXorOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::CastOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], false, body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::ConditionalOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], operands[2], Type::I1, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::DivOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::LoadOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::LogicalAndOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::LogicalOrOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::MulOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::RemOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::SubOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::SubscriptOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1..].to_vec(), body[operands[0]].ty.clone(), body.types(&operands[1..]), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::emitc::UnaryMinusOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::gpu::SubgroupMmaConstantMatrixOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::math::AbsF<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::math::CeilOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::math::FloorOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::math::FmaOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], operands[2], None, None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::math::RoundEvenOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::math::SqrtOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], None, ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::AccessChainOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1..].to_vec(), body[operands[0]].ty.clone(), body.types(&operands[1..]), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::BitCountOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::BitcastOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::BitwiseAndOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::BitwiseOrOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::BitwiseXorOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLAcosOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLAcoshOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLAsinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLAsinhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLAtan2Op<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLAtanOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLAtanhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLCbrtOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLCeilOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLClzOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLCosOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLCoshOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLErfOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLErfcOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLExp2Op<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLExpOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLFAbsOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLFMaxOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLFMinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLFloorOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLFmaOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], operands[2], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLLog10Op<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLLog2Op<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLLogOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLPowOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLRintOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLRoundOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLRsqrtOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLSAbsOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLSMaxOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLSMinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLSinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLSinhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLSqrtOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLTanOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLTanhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLTruncOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLUMaxOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CLUMinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::CompositeConstructOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0..].to_vec(), body.types(&operands[0..]), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ConvertFToSOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ConvertFToUOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ConvertSToFOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ConvertUToFOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FAddOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FConvertOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FDivOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FMulOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FNegateOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FOrdEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FOrdGreaterThanEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FOrdGreaterThanOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FOrdLessThanEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FOrdLessThanOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FOrdNotEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FRemOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FSubOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FUnordEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FUnordGreaterThanEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FUnordGreaterThanOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FUnordLessThanEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FUnordLessThanOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::FUnordNotEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLAcosOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLAcoshOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLAsinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLAsinhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLAtan2Op<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLAtanOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLAtanhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLCeilOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLCosOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLCoshOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLExp2Op<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLExpOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFAbsOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFClampOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], operands[2], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), body[operands[2]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFMaxOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFMinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFindILsbOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFindUMsbOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFloorOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLFmaOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], operands[2], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), body[operands[2]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLInverseSqrtOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLLog2Op<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLLogOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLNMaxOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLNMinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLPowOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLRoundEvenOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLSAbsOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLSMaxOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLSMinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLSinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLSinhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLSqrtOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLTanOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLTanhOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLTruncOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLUMaxOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::GLUMinOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IAddCarryOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IAddOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IMulOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::INotEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ISubBorrowOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ISubOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IsFiniteOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IsInfOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IsNanOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::IsNormalOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::LogicalAndOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::LogicalEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::LogicalNotEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::LogicalOrOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::NotOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::OrderedOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SConvertOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SDivOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SGreaterThanEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SGreaterThanOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SLessThanEqualOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SLessThanOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SMulExtendedOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SRemOp<'a> {
    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::SelectOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], operands[2], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ShiftLeftLogicalOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ShiftRightArithmeticOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ShiftRightLogicalOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::UConvertOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::UDivOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::UGreaterThanEqualOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::UGreaterThanOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ULessThanEqualOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::ULessThanOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::UModOp<'a> {
    const UNSIGNED: bool = true;

    fn from_operands(_: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::UMulExtendedOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), body[operands[1]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::spirv::UnorderedOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0], operands[1], body[operands[0]].ty.clone(), ty)
    }
}

impl<'a> FromOperands<'a> for mlirformat::vector::FromElementsOp<'a> {
    fn from_operands(body: &Body<'a>, operands: &[ValueId], ty: Type<'a>) -> Self {
        Self::new(operands[0..].to_vec(), body.types(&operands[0..]), ty)
    }
}

impl<'a> FromCompare<'a> for mlirformat::arith::CmpI<'a> {
    fn from_compare(body: &Body<'a>, predicate: i64, lhs: ValueId, rhs: ValueId, ty: Type<'a>) -> Self {
        let p = mlirformat::arith::CmpIPredicate::try_from(predicate).expect("an arith.cmpi predicate");
        Self::new(p, lhs, rhs, body[lhs].ty.clone(), ty)
    }
}

impl<'a> FromCompare<'a> for mlirformat::arith::CmpF<'a> {
    fn from_compare(body: &Body<'a>, predicate: i64, lhs: ValueId, rhs: ValueId, ty: Type<'a>) -> Self {
        let p = mlirformat::arith::CmpFPredicate::try_from(predicate).expect("an arith.cmpf predicate");
        Self::new(p, lhs, rhs, None, body[lhs].ty.clone(), ty)
    }
}
