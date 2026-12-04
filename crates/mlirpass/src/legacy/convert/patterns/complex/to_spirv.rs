use alloc::vec::Vec;
use mlirformat::complex;

use mlirformat::{Attribute, Type};

use crate::patterns;

use crate::{ConversionRewriter, OpId, ValueId};
use mlirformat::Const;
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ComplexToSpirv;

impl ComplexToSpirv {
    /// complex.add (`add`) or complex.sub, part by part
    fn elementwise(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], add: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let re = Self::bin(cr, add, p[0], p[2]);
        let im = Self::bin(cr, add, p[1], p[3]);
        Self::construct(cr, op, ty, re, im)
    }

    /// complex.eq (`eq`) or complex.neq
    fn compare<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], eq: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let ft = cr.ty(p[0]);
        let cmp = |cr: &mut Cr<'_, 'a, '_>, a: ValueId, b: ValueId| if eq { cr.emit(spirv::FOrdEqualOp { operand1: a, operand2: b, operand1_ty: ft.clone(), result: Type::I1, ..Default::default() }) } else { cr.emit(spirv::FUnordNotEqualOp { operand1: a, operand2: b, operand1_ty: ft.clone(), result: Type::I1, ..Default::default() }) };
        let re = cmp(cr, p[0], p[2]);
        let im = cmp(cr, p[1], p[3]);
        if eq {
            cr.replace_by(op, spirv::LogicalAndOp { operand1: re, operand2: im, operand1_ty: Type::I1, result: ty, ..Default::default() });
        } else {
            cr.replace_by(op, spirv::LogicalOrOp { operand1: re, operand2: im, operand1_ty: Type::I1, result: ty, ..Default::default() });
        }
        true
    }

    /// complex.neg (`both`) or complex.conj
    fn negate(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], both: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let et = cr.rw.body[p[0]].ty.clone();
        let re = if both { cr.emit(spirv::FNegateOp { operand: p[0], result: et.clone(), ..Default::default() }) } else { p[0] };
        let im = cr.emit(spirv::FNegateOp { operand: p[1], result: et, ..Default::default() });
        Self::construct(cr, op, ty, re, im)
    }

    fn result_ty<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Option<Type<'a>> {
        let r = cr.rw.body[op].results[0];
        cr.converted(&cr.rw.body[r].ty.clone())
    }

    fn element<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, i: i64) -> ValueId {
        let ty = cr.rw.body[v].ty.element_type().clone();
        cr.emit(spirv::CompositeExtractOp::new(v, Attribute::int_array_of(32, &[i]), cr.ty(v), ty))
    }

    fn parts(cr: &mut Cr<'_, '_, '_>, ops: &[ValueId]) -> Vec<ValueId> {
        ops.iter().flat_map(|v| [*v, *v].into_iter().zip([0, 1])).map(|(v, i)| Self::element(cr, v, i)).collect()
    }

    fn bin<'a>(cr: &mut Cr<'_, 'a, '_>, add: bool, a: ValueId, b: ValueId) -> ValueId {
        let ty = cr.rw.body[a].ty.clone();
        if add { cr.emit(spirv::FAddOp { operand1: a, operand2: b, result: ty, ..Default::default() }) } else { cr.emit(spirv::FSubOp { operand1: a, operand2: b, result: ty, ..Default::default() }) }
    }

    fn construct<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, ty: Type<'a>, re: ValueId, im: ValueId) -> bool {
        cr.replace_by(op, spirv::CompositeConstructOp { constituents: alloc::vec![re, im], constituents_ty: alloc::vec![cr.ty(re), cr.ty(im)], result: ty, ..Default::default() });
        true
    }

    fn abs(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], gl: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let rr = cr.emit(spirv::FMulOp { operand1: p[0], operand2: p[0], result: cr.ty(p[0]), ..Default::default() });
        let ii = cr.emit(spirv::FMulOp { operand1: p[1], operand2: p[1], result: cr.ty(p[1]), ..Default::default() });
        let sum = cr.emit(spirv::FAddOp { operand1: rr, operand2: ii, result: cr.ty(rr), ..Default::default() });
        if gl {
            cr.replace_by(op, spirv::GLSqrtOp { operand: sum, result: ty, ..Default::default() });
        } else {
            cr.replace_by(op, spirv::CLSqrtOp { operand: sum, result: ty, ..Default::default() });
        }
        true
    }

    fn part(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], i: i64) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        cr.replace_by(op, spirv::CompositeExtractOp::new(ops[0], Attribute::int_array_of(32, &[i]), cr.ty(ops[0]), ty));
        true
    }
}

#[patterns(converter)]
impl ComplexToSpirv {
    #[convert(complex::ConstantOp)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::ConstantOp<'a>) -> bool {
        let Some(ty @ Type::Shaped(_)) = Self::result_ty(cr, op) else { return false };
        let Some(Attribute::Array(parts)) = cr.rw.body[op].get("value") else { return false };
        let Some(values) = parts.iter().map(|p| Const::try_from(p).ok()?.splat_value()).collect::<Option<Vec<_>>>() else { return false };
        let value = match values[..] {
            [a, b] if a == b => Const::splat(a, ty.clone()),
            _ => Const { ty: ty.clone(), values, elements: true },
        };
        cr.replace_by(op, spirv::ConstantOp::new(value.into(), ty));
        true
    }

    #[convert(complex::CreateOp)]
    fn create<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::CreateOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        { let o_: &[ValueId] = &ops; cr.replace_by(op, spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: ty, ..Default::default() }) };
        true
    }

    #[convert(complex::ReOp)]
    fn re<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::ReOp<'a>) -> bool {
        Self::part(cr, op, operands, 0)
    }

    #[convert(complex::ImOp)]
    fn im<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::ImOp<'a>) -> bool {
        Self::part(cr, op, operands, 1)
    }

    #[convert(complex::AddOp)]
    fn add<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::AddOp<'a>) -> bool {
        Self::elementwise(cr, op, operands, true)
    }

    #[convert(complex::SubOp)]
    fn sub<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::SubOp<'a>) -> bool {
        Self::elementwise(cr, op, operands, false)
    }

    #[convert(complex::EqualOp)]
    fn equal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::EqualOp<'a>) -> bool {
        Self::compare(cr, op, operands, true)
    }

    #[convert(complex::NotEqualOp)]
    fn not_equal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::NotEqualOp<'a>) -> bool {
        Self::compare(cr, op, operands, false)
    }

    #[convert(complex::NegOp)]
    fn neg<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::NegOp<'a>) -> bool {
        Self::negate(cr, op, operands, true)
    }

    #[convert(complex::ConjOp)]
    fn conj<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::ConjOp<'a>) -> bool {
        Self::negate(cr, op, operands, false)
    }

    #[convert(complex::MulOp)]
    fn mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::MulOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let (a, b, c, d) = (p[0], p[1], p[2], p[3]);
        let ac = cr.emit(spirv::FMulOp { operand1: a, operand2: c, result: cr.ty(a), ..Default::default() });
        let bd = cr.emit(spirv::FMulOp { operand1: b, operand2: d, result: cr.ty(b), ..Default::default() });
        let ad = cr.emit(spirv::FMulOp { operand1: a, operand2: d, result: cr.ty(a), ..Default::default() });
        let bc = cr.emit(spirv::FMulOp { operand1: b, operand2: c, result: cr.ty(b), ..Default::default() });
        let re = cr.emit(spirv::FSubOp { operand1: ac, operand2: bd, result: cr.ty(ac), ..Default::default() });
        let im = cr.emit(spirv::FAddOp { operand1: ad, operand2: bc, result: cr.ty(ad), ..Default::default() });
        Self::construct(cr, op, ty, re, im)
    }

    #[convert(complex::DivOp)]
    fn div<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::DivOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let (a, b, c, d) = (p[0], p[1], p[2], p[3]);
        let ac = cr.emit(spirv::FMulOp { operand1: a, operand2: c, result: cr.ty(a), ..Default::default() });
        let bd = cr.emit(spirv::FMulOp { operand1: b, operand2: d, result: cr.ty(b), ..Default::default() });
        let bc = cr.emit(spirv::FMulOp { operand1: b, operand2: c, result: cr.ty(b), ..Default::default() });
        let ad = cr.emit(spirv::FMulOp { operand1: a, operand2: d, result: cr.ty(a), ..Default::default() });
        let cc = cr.emit(spirv::FMulOp { operand1: c, operand2: c, result: cr.ty(c), ..Default::default() });
        let dd = cr.emit(spirv::FMulOp { operand1: d, operand2: d, result: cr.ty(d), ..Default::default() });
        let denom = cr.emit(spirv::FAddOp { operand1: cc, operand2: dd, result: cr.ty(cc), ..Default::default() });
        let num_re = cr.emit(spirv::FAddOp { operand1: ac, operand2: bd, result: cr.ty(ac), ..Default::default() });
        let num_im = cr.emit(spirv::FSubOp { operand1: bc, operand2: ad, result: cr.ty(bc), ..Default::default() });
        let re = cr.emit(spirv::FDivOp { operand1: num_re, operand2: denom, result: cr.ty(num_re), ..Default::default() });
        let im = cr.emit(spirv::FDivOp { operand1: num_im, operand2: denom, result: cr.ty(num_im), ..Default::default() });
        Self::construct(cr, op, ty, re, im)
    }

    #[convert(complex::AbsOp)]
    fn abs_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::AbsOp<'a>) -> bool {
        Self::abs(cr, op, operands, true)
    }

    #[convert(complex::AbsOp)]
    fn abs_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::AbsOp<'a>) -> bool {
        Self::abs(cr, op, operands, false)
    }
}
