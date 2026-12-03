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
        let cmp = |cr: &mut Cr<'_, 'a, '_>, a: ValueId, b: ValueId| if eq { cr.emit(spirv::FOrdEqualOp::new(a, b, ft.clone(), Type::I1)) } else { cr.emit(spirv::FUnordNotEqualOp::new(a, b, ft.clone(), Type::I1)) };
        let re = cmp(cr, p[0], p[2]);
        let im = cmp(cr, p[1], p[3]);
        if eq {
            cr.replace_by(op, spirv::LogicalAndOp::new(re, im, Type::I1, ty));
        } else {
            cr.replace_by(op, spirv::LogicalOrOp::new(re, im, Type::I1, ty));
        }
        true
    }

    /// complex.neg (`both`) or complex.conj
    fn negate(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], both: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let et = cr.rw.body[p[0]].ty.clone();
        let re = if both { cr.emit(spirv::FNegateOp::new(p[0], et.clone())) } else { p[0] };
        let im = cr.emit(spirv::FNegateOp::new(p[1], et));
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
        if add { cr.emit(spirv::FAddOp::new(a, b, ty)) } else { cr.emit(spirv::FSubOp::new(a, b, ty)) }
    }

    fn construct<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, ty: Type<'a>, re: ValueId, im: ValueId) -> bool {
        cr.replace_by(op, spirv::CompositeConstructOp::new(alloc::vec![re, im], alloc::vec![cr.ty(re), cr.ty(im)], ty));
        true
    }

    fn abs(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], gl: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let rr = cr.emit(spirv::FMulOp::new(p[0], p[0], cr.ty(p[0])));
        let ii = cr.emit(spirv::FMulOp::new(p[1], p[1], cr.ty(p[1])));
        let sum = cr.emit(spirv::FAddOp::new(rr, ii, cr.ty(rr)));
        if gl {
            cr.replace_by(op, spirv::GLSqrtOp::new(sum, ty));
        } else {
            cr.replace_by(op, spirv::CLSqrtOp::new(sum, ty));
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
        { let o_: &[ValueId] = &ops; cr.replace_by(op, spirv::CompositeConstructOp::new(o_[0..].to_vec(), cr.rw.body.types(&o_[0..]), ty)) };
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
        let ac = cr.emit(spirv::FMulOp::new(a, c, cr.ty(a)));
        let bd = cr.emit(spirv::FMulOp::new(b, d, cr.ty(b)));
        let ad = cr.emit(spirv::FMulOp::new(a, d, cr.ty(a)));
        let bc = cr.emit(spirv::FMulOp::new(b, c, cr.ty(b)));
        let re = cr.emit(spirv::FSubOp::new(ac, bd, cr.ty(ac)));
        let im = cr.emit(spirv::FAddOp::new(ad, bc, cr.ty(ad)));
        Self::construct(cr, op, ty, re, im)
    }

    #[convert(complex::DivOp)]
    fn div<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::DivOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let (a, b, c, d) = (p[0], p[1], p[2], p[3]);
        let ac = cr.emit(spirv::FMulOp::new(a, c, cr.ty(a)));
        let bd = cr.emit(spirv::FMulOp::new(b, d, cr.ty(b)));
        let bc = cr.emit(spirv::FMulOp::new(b, c, cr.ty(b)));
        let ad = cr.emit(spirv::FMulOp::new(a, d, cr.ty(a)));
        let cc = cr.emit(spirv::FMulOp::new(c, c, cr.ty(c)));
        let dd = cr.emit(spirv::FMulOp::new(d, d, cr.ty(d)));
        let denom = cr.emit(spirv::FAddOp::new(cc, dd, cr.ty(cc)));
        let num_re = cr.emit(spirv::FAddOp::new(ac, bd, cr.ty(ac)));
        let num_im = cr.emit(spirv::FSubOp::new(bc, ad, cr.ty(bc)));
        let re = cr.emit(spirv::FDivOp::new(num_re, denom, cr.ty(num_re)));
        let im = cr.emit(spirv::FDivOp::new(num_im, denom, cr.ty(num_im)));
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
