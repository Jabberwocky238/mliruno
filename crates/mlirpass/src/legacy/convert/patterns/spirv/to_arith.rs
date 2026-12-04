use alloc::vec::Vec;


use mlirformat::arith::{CmpFPredicate, CmpIPredicate};
use mlirformat::{arith, math, spirv, vector, vector_hand, Attribute, Type};

use crate::{Attrs, ConversionRewriter, OpId, ValueId, patterns};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct SpirvToArith;

#[patterns]
#[map(spirv::FAddOp => arith::AddF, via = Self::plain)]
#[map(spirv::FSubOp => arith::SubF, via = Self::plain)]
#[map(spirv::FMulOp => arith::MulF, via = Self::plain)]
#[map(spirv::FDivOp => arith::DivF, via = Self::plain)]
#[map(spirv::FNegateOp => arith::NegF, via = Self::plain)]
#[map(spirv::IAddOp => arith::AddI, via = Self::plain)]
#[map(spirv::ISubOp => arith::SubI, via = Self::plain)]
#[map(spirv::IMulOp => arith::MulI, via = Self::plain)]
#[map(spirv::BitwiseAndOp => arith::AndI, via = Self::plain)]
#[map(spirv::BitwiseOrOp => arith::OrI, via = Self::plain)]
#[map(spirv::BitwiseXorOp => arith::XOrI, via = Self::plain)]
#[map(spirv::ShiftLeftLogicalOp => arith::ShLI, via = Self::plain)]
#[map(spirv::ShiftRightLogicalOp => arith::ShRUI, via = Self::plain)]
#[map(spirv::ShiftRightArithmeticOp => arith::ShRSI, via = Self::plain)]
#[map(spirv::SelectOp => arith::Select, via = Self::plain)]
#[map(spirv::LogicalAndOp => arith::AndI, via = Self::plain)]
#[map(spirv::LogicalOrOp => arith::OrI, via = Self::plain)]
#[map(spirv::LogicalEqualOp => arith::CmpI, via = Self::cmp(CmpIPredicate::eq as i64))]
#[map(spirv::LogicalNotEqualOp => arith::CmpI, via = Self::cmp(CmpIPredicate::ne as i64))]
#[map(spirv::ConvertFToSOp => arith::FPToSI, via = Self::plain)]
#[map(spirv::ConvertFToUOp => arith::FPToUI, via = Self::plain)]
#[map(spirv::ConvertSToFOp => arith::SIToFP, via = Self::plain)]
#[map(spirv::ConvertUToFOp => arith::UIToFP, via = Self::plain)]
#[map(spirv::BitcastOp => arith::Bitcast, via = Self::plain)]
#[map(spirv::GLFloorOp => math::FloorOp, via = Self::plain)]
#[map(spirv::GLCeilOp => math::CeilOp, via = Self::plain)]
#[map(spirv::GLFAbsOp => math::AbsF, via = Self::plain)]
#[map(spirv::GLSqrtOp => math::SqrtOp, via = Self::plain)]
#[map(spirv::GLFmaOp => math::FmaOp, via = Self::plain)]
#[map(spirv::GLRoundEvenOp => math::RoundEvenOp, via = Self::plain)]
#[map(spirv::GLFMinOp => arith::MinNumF, via = Self::plain)]
#[map(spirv::GLFMaxOp => arith::MaxNumF, via = Self::plain)]
#[map(spirv::GLSMinOp => arith::MinSI, via = Self::plain)]
#[map(spirv::GLSMaxOp => arith::MaxSI, via = Self::plain)]
#[map(spirv::GLUMinOp => arith::MinUI, via = Self::plain)]
#[map(spirv::GLUMaxOp => arith::MaxUI, via = Self::plain)]
#[map(spirv::CompositeConstructOp => vector::FromElementsOp, via = Self::plain)]
#[map(spirv::FOrdEqualOp => arith::CmpF, via = Self::cmp(CmpFPredicate::oeq as i64))]
#[map(spirv::FOrdNotEqualOp => arith::CmpF, via = Self::cmp(CmpFPredicate::one as i64))]
#[map(spirv::FOrdLessThanOp => arith::CmpF, via = Self::cmp(CmpFPredicate::olt as i64))]
#[map(spirv::FOrdLessThanEqualOp => arith::CmpF, via = Self::cmp(CmpFPredicate::ole as i64))]
#[map(spirv::FOrdGreaterThanOp => arith::CmpF, via = Self::cmp(CmpFPredicate::ogt as i64))]
#[map(spirv::FOrdGreaterThanEqualOp => arith::CmpF, via = Self::cmp(CmpFPredicate::oge as i64))]
#[map(spirv::FUnordNotEqualOp => arith::CmpF, via = Self::cmp(CmpFPredicate::une as i64))]
#[map(spirv::IEqualOp => arith::CmpI, via = Self::cmp(CmpIPredicate::eq as i64))]
#[map(spirv::INotEqualOp => arith::CmpI, via = Self::cmp(CmpIPredicate::ne as i64))]
#[map(spirv::SLessThanOp => arith::CmpI, via = Self::cmp(CmpIPredicate::slt as i64))]
#[map(spirv::SLessThanEqualOp => arith::CmpI, via = Self::cmp(CmpIPredicate::sle as i64))]
#[map(spirv::SGreaterThanOp => arith::CmpI, via = Self::cmp(CmpIPredicate::sgt as i64))]
#[map(spirv::SGreaterThanEqualOp => arith::CmpI, via = Self::cmp(CmpIPredicate::sge as i64))]
#[map(spirv::ULessThanOp => arith::CmpI, via = Self::cmp(CmpIPredicate::ult as i64))]
#[map(spirv::UGreaterThanOp => arith::CmpI, via = Self::cmp(CmpIPredicate::ugt as i64))]
impl SpirvToArith {
    /// `op` as a `T` of the same operands and result type
    fn plain<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.rw.body.result_ty(op);
        let new = to.make(&cr.rw.body, &ops, ty);
        cr.replace_box(op, new);
        true
    }

    /// `op` as a comparison `T` of predicate `pred`
    fn cmp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, pred: i64) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.rw.body.result_ty(op);
        let new = to.compare(&cr.rw.body, pred, ops[0], ops[1], ty);
        cr.replace_box(op, new);
        true
    }

    /// A spirv index list (an array of integers) as a dense i64 array
    fn indices<'a>(a: &Attribute<'a>) -> Option<Attribute<'a>> {
        let Attribute::Array(v) = a else { return None };
        let v: Vec<i64> = v.iter().map(Attrs::as_int).collect::<Result<_, _>>().ok()?;
        Some(Attribute::dense_i64(&v))
    }

    #[convert(spirv::ConstantOp)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: spirv::ConstantOp<'a>) -> bool {
        cr.replace_by(op, arith::Constant { value: c.value, result: c.constant, ..Default::default() });
        true
    }

    #[convert(spirv::CompositeExtractOp)]
    fn extract<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], e: spirv::CompositeExtractOp<'a>) -> bool {
        let (Some(ops), Some(at)) = (Cr::one_to_one(operands), Self::indices(&e.indices)) else { return false };
        let src_ty = cr.ty(ops[0]);
        cr.replace_by(op, vector::ExtractOp { source: ops[0], static_position: at, source_ty: src_ty, dynamic_position_ty: Type::Index, result: e.component, ..Default::default() });
        true
    }

    /// `!x` on booleans: `x == false`
    #[convert(spirv::LogicalNotOp)]
    fn not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], n: spirv::LogicalNotOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = n.result;
        let mut no = cr.emit(arith::Constant { value: Attribute::Bool(false), result: Type::I1, ..Default::default() });
        if ty != Type::I1 {
            no = cr.emit(vector::BroadcastOp { source: no, source_ty: Type::I1, vector: ty.clone(), ..Default::default() });
        }
        let operand_ty = cr.ty(ops[0]);
        cr.replace_by(op, arith::CmpI { predicate: CmpIPredicate::eq, lhs: ops[0], rhs: no, ty: operand_ty, result: ty, ..Default::default() });
        true
    }

    #[convert(spirv::CompositeInsertOp)]
    fn insert<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], ins: spirv::CompositeInsertOp<'a>) -> bool {
        let (Some(ops), Some(at)) = (Cr::one_to_one(operands), Self::indices(&ins.indices)) else { return false };
        let value_ty = cr.ty(ops[0]);
        cr.replace_by(op, vector::InsertOp { value_to_store: ops[0], dest: ops[1], static_position: at, value_to_store_ty: value_ty, dynamic_position_ty: Type::Index, result: ins.result, ..Default::default() });
        true
    }

    #[convert(spirv::VectorShuffleOp)]
    fn shuffle<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], sh: spirv::VectorShuffleOp<'a>) -> bool {
        let (Some(ops), Some(mask)) = (Cr::one_to_one(operands), Self::indices(&sh.components)) else { return false };
        let (t1, t2) = (cr.ty(ops[0]), cr.ty(ops[1]));
        cr.replace_by(op, vector_hand::Shuffle { v1: ops[0], v2: ops[1], mask, v1_ty: t1, v2_ty: t2, vector: sh.result, ..Default::default() });
        true
    }
}
