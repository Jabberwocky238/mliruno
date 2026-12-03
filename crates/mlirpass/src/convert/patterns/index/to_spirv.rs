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
    fn op<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, ops: &[ValueId], ty: &Type<'a>) -> ValueId {
        cr.emit(T::from_operands(&cr.rw.body, &ops, ty.clone()))
    }

    fn ew<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        ArithToSpirv::elementwise::<T>(cr, op, operands, ArithSpirvOptions { no_wrap: false, emulate_floats: true })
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
        let m_pos = Self::op::<spirv::SGreaterThanOp>(cr, &[m, zero], &Type::I1);
        let x = Self::op::<spirv::SelectOp>(cr, &[m_pos, neg_one, pos_one], &t);
        let n_plus_x = Self::op::<spirv::IAddOp>(cr, &[n, x], &t);
        let q = Self::op::<spirv::SDivOp>(cr, &[n_plus_x, m], &t);
        let pos = Self::op::<spirv::IAddOp>(cr, &[q, pos_one], &t);
        let neg_n = Self::op::<spirv::ISubOp>(cr, &[zero, n], &t);
        let neg_q = Self::op::<spirv::SDivOp>(cr, &[neg_n, m], &t);
        let neg = Self::op::<spirv::ISubOp>(cr, &[zero, neg_q], &t);
        let n_pos = Self::op::<spirv::SGreaterThanOp>(cr, &[n, zero], &Type::I1);
        let same = Self::op::<spirv::LogicalEqualOp>(cr, &[n_pos, m_pos], &Type::I1);
        let nz = Self::op::<spirv::INotEqualOp>(cr, &[n, zero], &Type::I1);
        let cmp = Self::op::<spirv::LogicalAndOp>(cr, &[same, nz], &Type::I1);
        cr.replace_by(op, spirv::SelectOp::new(cmp, pos, neg, cr.ty(cmp), t));
        true
    }

    #[convert(index::CeilDivUOp)]
    fn ceildivu<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: index::CeilDivUOp<'a>) -> bool {
        let Some((n, m, t)) = Self::binary(cr, operands) else { return false };
        let (zero, one) = (Self::int(cr, &t, 0), Self::int(cr, &t, 1));
        let minus_one = Self::op::<spirv::ISubOp>(cr, &[n, one], &t);
        let q = Self::op::<spirv::UDivOp>(cr, &[minus_one, m], &t);
        let plus_one = Self::op::<spirv::IAddOp>(cr, &[q, one], &t);
        let cmp = Self::op::<spirv::IEqualOp>(cr, &[n, zero], &Type::I1);
        cr.replace_by(op, spirv::SelectOp::new(cmp, zero, plus_one, cr.ty(cmp), t));
        true
    }

    #[convert(index::FloorDivSOp)]
    fn floordivs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: index::FloorDivSOp<'a>) -> bool {
        let Some((n, m, t)) = Self::binary(cr, operands) else { return false };
        let (zero, pos_one, neg_one) = (Self::int(cr, &t, 0), Self::int(cr, &t, 1), Self::int(cr, &t, -1));
        let m_neg = Self::op::<spirv::SLessThanOp>(cr, &[m, zero], &Type::I1);
        let x = Self::op::<spirv::SelectOp>(cr, &[m_neg, pos_one, neg_one], &t);
        let x_minus_n = Self::op::<spirv::ISubOp>(cr, &[x, n], &t);
        let q = Self::op::<spirv::SDivOp>(cr, &[x_minus_n, m], &t);
        let neg = Self::op::<spirv::ISubOp>(cr, &[neg_one, q], &t);
        let pos = Self::op::<spirv::SDivOp>(cr, &[n, m], &t);
        let n_neg = Self::op::<spirv::SLessThanOp>(cr, &[n, zero], &Type::I1);
        let diff = Self::op::<spirv::LogicalNotEqualOp>(cr, &[n_neg, m_neg], &Type::I1);
        let nz = Self::op::<spirv::INotEqualOp>(cr, &[n, zero], &Type::I1);
        let cmp = Self::op::<spirv::LogicalAndOp>(cr, &[diff, nz], &Type::I1);
        cr.replace_by(op, spirv::SelectOp::new(cmp, pos, neg, cr.ty(cmp), t));
        true
    }

    /// `casts`, `castu` as the conversion `T`, or nothing when the types are the same
    fn cast<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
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
            let new = T::from_operands(&cr.rw.body, &ops, dst);
            cr.replace_by(op, new);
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
            "eq" => cr.replace_by(op, spirv::IEqualOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "ne" => cr.replace_by(op, spirv::INotEqualOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "sge" => cr.replace_by(op, spirv::SGreaterThanEqualOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "sgt" => cr.replace_by(op, spirv::SGreaterThanOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "sle" => cr.replace_by(op, spirv::SLessThanEqualOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "slt" => cr.replace_by(op, spirv::SLessThanOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "uge" => cr.replace_by(op, spirv::UGreaterThanEqualOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "ugt" => cr.replace_by(op, spirv::UGreaterThanOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "ule" => cr.replace_by(op, spirv::ULessThanEqualOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
            "ult" => cr.replace_by(op, spirv::ULessThanOp::new(ops[0], ops[1], cr.ty(ops[0]), ty[0].clone())),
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
