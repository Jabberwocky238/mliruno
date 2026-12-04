use alloc::vec::Vec;

use mlirformat::{index, Attribute, Type};

use crate::patterns;

use crate::{ArithSpirvOptions, ArithToSpirv, ConversionRewriter, OpId, ValueId};
use mlirformat::Const;
use crate::prelude::*;
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct IndexToSpirv;

impl IndexToSpirv {
    fn op<'a>(cr: &mut Cr<'_, 'a, '_>, ops: &[ValueId], ty: &Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId {
        cr.emit_box(to.make(&cr.rw.body, &ops, ty.clone()))
    }

    fn ew<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>) -> bool {
        ArithToSpirv::elementwise(cr, op, operands, to, ArithSpirvOptions { no_wrap: false, emulate_floats: true })
    }

    fn int<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>, v: i64) -> ValueId {
        let w = ty.bit_width().unwrap_or(32);
        cr.spirv_const(ty.clone(), Const::int(mlirformat::ApInt::new(w, i128::from(v)), ty.clone()).into())
    }

    fn binary<'a>(cr: &Cr<'_, 'a, '_>, operands: &[Vec<ValueId>]) -> Option<(ValueId, ValueId, Type<'a>)> {
        let [n, m] = Cr::one_to_one(operands)?[..] else { return None };
        Some((n, m, cr.rw.body[n].ty.clone()))
    }

    fn index<'a>(cr: &Cr<'_, 'a, '_>) -> Option<Type<'a>> {
        cr.converted(&Type::Index)
    }
}

#[patterns(converter)]
#[map(index::CastSOp => spirv::SConvertOp, via = Self::cast)]
#[map(index::CastUOp => spirv::UConvertOp, via = Self::cast)]
#[map(index::MaxSOp => spirv::CLSMaxOp, via = Self::ew)]
#[map(index::MaxUOp => spirv::CLUMaxOp, via = Self::ew)]
#[map(index::MinSOp => spirv::CLSMinOp, via = Self::ew)]
#[map(index::MinUOp => spirv::CLUMinOp, via = Self::ew)]
#[map(index::AddOp => spirv::IAddOp, via = Self::ew)]
#[map(index::SubOp => spirv::ISubOp, via = Self::ew)]
#[map(index::MulOp => spirv::IMulOp, via = Self::ew)]
#[map(index::DivSOp => spirv::SDivOp, via = Self::ew)]
#[map(index::DivUOp => spirv::UDivOp, via = Self::ew)]
#[map(index::RemSOp => spirv::SRemOp, via = Self::ew)]
#[map(index::RemUOp => spirv::UModOp, via = Self::ew)]
#[map(index::MaxSOp => spirv::GLSMaxOp, via = Self::ew)]
#[map(index::MaxUOp => spirv::GLUMaxOp, via = Self::ew)]
#[map(index::MinSOp => spirv::GLSMinOp, via = Self::ew)]
#[map(index::MinUOp => spirv::GLUMinOp, via = Self::ew)]
#[map(index::ShlOp => spirv::ShiftLeftLogicalOp, via = Self::ew)]
#[map(index::ShrSOp => spirv::ShiftRightArithmeticOp, via = Self::ew)]
#[map(index::ShrUOp => spirv::ShiftRightLogicalOp, via = Self::ew)]
#[map(index::AndOp => spirv::BitwiseAndOp, via = Self::ew)]
#[map(index::OrOp => spirv::BitwiseOrOp, via = Self::ew)]
#[map(index::XOrOp => spirv::BitwiseXorOp, via = Self::ew)]
impl IndexToSpirv {
    #[convert(index::BoolConstantOp)]
    fn bool_constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: index::BoolConstantOp<'a>) -> bool {
        cr.replace_by(op, spirv::ConstantOp::new(c.value, Type::I1));
        true
    }

    #[convert(index::ConstantOp)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: index::ConstantOp<'a>) -> bool {
        let Some(ty) = Self::index(cr) else { return false };
        let w = ty.bit_width().unwrap_or(32);
        let value: Attribute = Const::int(mlirformat::ApInt::new(w, i128::from(c.value)), ty.clone()).into();
        cr.replace_by(op, spirv::ConstantOp::new(value, ty));
        true
    }

    #[convert(index::CeilDivSOp)]
    fn ceildivs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: index::CeilDivSOp<'a>) -> bool {
        let Some((n, m, t)) = Self::binary(cr, operands) else { return false };
        let (zero, pos_one, neg_one) = (Self::int(cr, &t, 0), Self::int(cr, &t, 1), Self::int(cr, &t, -1));
        let m_pos = Self::op(cr, &[m, zero], &Type::I1, crate::map_target!(spirv::SGreaterThanOp));
        let x = Self::op(cr, &[m_pos, neg_one, pos_one], &t, crate::map_target!(spirv::SelectOp));
        let n_plus_x = Self::op(cr, &[n, x], &t, crate::map_target!(spirv::IAddOp));
        let q = Self::op(cr, &[n_plus_x, m], &t, crate::map_target!(spirv::SDivOp));
        let pos = Self::op(cr, &[q, pos_one], &t, crate::map_target!(spirv::IAddOp));
        let neg_n = Self::op(cr, &[zero, n], &t, crate::map_target!(spirv::ISubOp));
        let neg_q = Self::op(cr, &[neg_n, m], &t, crate::map_target!(spirv::SDivOp));
        let neg = Self::op(cr, &[zero, neg_q], &t, crate::map_target!(spirv::ISubOp));
        let n_pos = Self::op(cr, &[n, zero], &Type::I1, crate::map_target!(spirv::SGreaterThanOp));
        let same = Self::op(cr, &[n_pos, m_pos], &Type::I1, crate::map_target!(spirv::LogicalEqualOp));
        let nz = Self::op(cr, &[n, zero], &Type::I1, crate::map_target!(spirv::INotEqualOp));
        let cmp = Self::op(cr, &[same, nz], &Type::I1, crate::map_target!(spirv::LogicalAndOp));
        cr.replace_by(op, spirv::SelectOp { condition: cmp, true_value: pos, false_value: neg, condition_ty: cr.ty(cmp), result: t, ..Default::default() });
        true
    }

    #[convert(index::CeilDivUOp)]
    fn ceildivu<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: index::CeilDivUOp<'a>) -> bool {
        let Some((n, m, t)) = Self::binary(cr, operands) else { return false };
        let (zero, one) = (Self::int(cr, &t, 0), Self::int(cr, &t, 1));
        let minus_one = Self::op(cr, &[n, one], &t, crate::map_target!(spirv::ISubOp));
        let q = Self::op(cr, &[minus_one, m], &t, crate::map_target!(spirv::UDivOp));
        let plus_one = Self::op(cr, &[q, one], &t, crate::map_target!(spirv::IAddOp));
        let cmp = Self::op(cr, &[n, zero], &Type::I1, crate::map_target!(spirv::IEqualOp));
        cr.replace_by(op, spirv::SelectOp { condition: cmp, true_value: zero, false_value: plus_one, condition_ty: cr.ty(cmp), result: t, ..Default::default() });
        true
    }

    #[convert(index::FloorDivSOp)]
    fn floordivs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: index::FloorDivSOp<'a>) -> bool {
        let Some((n, m, t)) = Self::binary(cr, operands) else { return false };
        let (zero, pos_one, neg_one) = (Self::int(cr, &t, 0), Self::int(cr, &t, 1), Self::int(cr, &t, -1));
        let m_neg = Self::op(cr, &[m, zero], &Type::I1, crate::map_target!(spirv::SLessThanOp));
        let x = Self::op(cr, &[m_neg, pos_one, neg_one], &t, crate::map_target!(spirv::SelectOp));
        let x_minus_n = Self::op(cr, &[x, n], &t, crate::map_target!(spirv::ISubOp));
        let q = Self::op(cr, &[x_minus_n, m], &t, crate::map_target!(spirv::SDivOp));
        let neg = Self::op(cr, &[neg_one, q], &t, crate::map_target!(spirv::ISubOp));
        let pos = Self::op(cr, &[n, m], &t, crate::map_target!(spirv::SDivOp));
        let n_neg = Self::op(cr, &[n, zero], &Type::I1, crate::map_target!(spirv::SLessThanOp));
        let diff = Self::op(cr, &[n_neg, m_neg], &Type::I1, crate::map_target!(spirv::LogicalNotEqualOp));
        let nz = Self::op(cr, &[n, zero], &Type::I1, crate::map_target!(spirv::INotEqualOp));
        let cmp = Self::op(cr, &[diff, nz], &Type::I1, crate::map_target!(spirv::LogicalAndOp));
        cr.replace_by(op, spirv::SelectOp { condition: cmp, true_value: pos, false_value: neg, condition_ty: cr.ty(cmp), result: t, ..Default::default() });
        true
    }

    /// `casts`, `castu` as the conversion `T`, or nothing when the types are the same
    fn cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>) -> bool {
        let Some(index) = Self::index(cr) else { return false };
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let as_index = |v: ValueId| match &cr.rw.body[v].ty {
            Type::Index => index.clone(),
            t => t.clone(),
        };
        let (src, dst) = (as_index(ops[0]), as_index(cr.rw.body[op].results[0]));
        if src == dst {
            cr.replace_values(op, &ops);
        } else {
            let new = to.make(&cr.rw.body, &ops, dst);
            cr.replace_box(op, new);
        }
        true
    }

    #[convert(index::CmpOp)]
    fn cmp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: index::CmpOp<'a>) -> bool {
        let Attribute::Extended { ext, .. } = &c.pred else { return false };
        let body = ext.inner().unwrap_or("");
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = [Type::I1];
        match body.rsplit(' ').next().unwrap_or(body) {
            "eq" => cr.replace_by(op, spirv::IEqualOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "ne" => cr.replace_by(op, spirv::INotEqualOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "sge" => cr.replace_by(op, spirv::SGreaterThanEqualOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "sgt" => cr.replace_by(op, spirv::SGreaterThanOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "sle" => cr.replace_by(op, spirv::SLessThanEqualOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "slt" => cr.replace_by(op, spirv::SLessThanOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "uge" => cr.replace_by(op, spirv::UGreaterThanEqualOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "ugt" => cr.replace_by(op, spirv::UGreaterThanOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "ule" => cr.replace_by(op, spirv::ULessThanEqualOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            "ult" => cr.replace_by(op, spirv::ULessThanOp { operand1: ops[0], operand2: ops[1], operand1_ty: cr.ty(ops[0]), result: ty[0].clone(), ..Default::default() }),
            _ => return false,
        };
        true
    }

    #[convert(index::SizeOfOp)]
    fn sizeof<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: index::SizeOfOp<'a>) -> bool {
        let Some(ty) = Self::index(cr) else { return false };
        let w = ty.bit_width().unwrap_or(32);
        let v = Self::int(cr, &ty, i64::from(w));
        cr.replace_values(op, &[v]);
        true
    }
}
