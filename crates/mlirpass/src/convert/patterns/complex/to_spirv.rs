use alloc::vec::Vec;
use mlirformat::complex;

use mlirformat::{Attribute, Type};

use crate::patterns;

use crate::{ConversionRewriter, OpData, OpId, ValueId};
use mlirformat::Const;
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ComplexToSpirv;

impl ComplexToSpirv {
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

    fn bin<'a>(cr: &mut Cr<'_, 'a, '_>, name: &str, a: ValueId, b: ValueId) -> ValueId {
        let ty = cr.rw.body[a].ty.clone();
        cr.build(OpData::build(name).operands(&[a, b]), ty)
    }

    fn construct<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, ty: Type<'a>, re: ValueId, im: ValueId) -> bool {
        cr.replace_by(op, spirv::CompositeConstructOp::new(alloc::vec![re, im], alloc::vec![cr.ty(re), cr.ty(im)], ty));
        true
    }

    fn abs(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], sqrt: &str) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let rr = Self::bin(cr, "spirv.FMul", p[0], p[0]);
        let ii = Self::bin(cr, "spirv.FMul", p[1], p[1]);
        let sum = Self::bin(cr, "spirv.FAdd", rr, ii);
        cr.replace_new(op, OpData::build(sqrt).operands(&[sum]), &[ty]);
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
        cr.replace_gen::<spirv::CompositeConstructOp>(op, &ops, &[ty]);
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

    #[convert("complex.add", "complex.sub")]
    fn elementwise(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let name = if cr.rw.body[op].is::<complex::AddOp>() { "spirv.FAdd" } else { "spirv.FSub" };
        let p = Self::parts(cr, &ops);
        let re = Self::bin(cr, name, p[0], p[2]);
        let im = Self::bin(cr, name, p[1], p[3]);
        Self::construct(cr, op, ty, re, im)
    }

    #[convert("complex.eq", "complex.neq")]
    fn compare(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let (cmp, combine) = if cr.rw.body[op].is::<complex::EqualOp>() { ("spirv.FOrdEqual", "spirv.LogicalAnd") } else { ("spirv.FUnordNotEqual", "spirv.LogicalOr") };
        let p = Self::parts(cr, &ops);
        let re = cr.build(OpData::build(cmp).operands(&[p[0], p[2]]), Type::I1);
        let im = cr.build(OpData::build(cmp).operands(&[p[1], p[3]]), Type::I1);
        cr.replace_new(op, OpData::build(combine).operands(&[re, im]), &[ty]);
        true
    }

    #[convert(complex::MulOp)]
    fn mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::MulOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let (a, b, c, d) = (p[0], p[1], p[2], p[3]);
        let ac = Self::bin(cr, "spirv.FMul", a, c);
        let bd = Self::bin(cr, "spirv.FMul", b, d);
        let ad = Self::bin(cr, "spirv.FMul", a, d);
        let bc = Self::bin(cr, "spirv.FMul", b, c);
        let re = Self::bin(cr, "spirv.FSub", ac, bd);
        let im = Self::bin(cr, "spirv.FAdd", ad, bc);
        Self::construct(cr, op, ty, re, im)
    }

    #[convert(complex::DivOp)]
    fn div<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::DivOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let (a, b, c, d) = (p[0], p[1], p[2], p[3]);
        let ac = Self::bin(cr, "spirv.FMul", a, c);
        let bd = Self::bin(cr, "spirv.FMul", b, d);
        let bc = Self::bin(cr, "spirv.FMul", b, c);
        let ad = Self::bin(cr, "spirv.FMul", a, d);
        let cc = Self::bin(cr, "spirv.FMul", c, c);
        let dd = Self::bin(cr, "spirv.FMul", d, d);
        let denom = Self::bin(cr, "spirv.FAdd", cc, dd);
        let num_re = Self::bin(cr, "spirv.FAdd", ac, bd);
        let num_im = Self::bin(cr, "spirv.FSub", bc, ad);
        let re = Self::bin(cr, "spirv.FDiv", num_re, denom);
        let im = Self::bin(cr, "spirv.FDiv", num_im, denom);
        Self::construct(cr, op, ty, re, im)
    }

    #[convert("complex.neg", "complex.conj")]
    fn negate(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let p = Self::parts(cr, &ops);
        let et = cr.rw.body[p[0]].ty.clone();
        let re = if cr.rw.body[op].is::<complex::NegOp>() { cr.emit(spirv::FNegateOp::new(p[0], et.clone())) } else { p[0] };
        let im = cr.emit(spirv::FNegateOp::new(p[1], et));
        Self::construct(cr, op, ty, re, im)
    }

    #[convert(complex::AbsOp)]
    fn abs_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::AbsOp<'a>) -> bool {
        Self::abs(cr, op, operands, "spirv.GL.Sqrt")
    }

    #[convert(complex::AbsOp)]
    fn abs_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: complex::AbsOp<'a>) -> bool {
        Self::abs(cr, op, operands, "spirv.CL.sqrt")
    }
}
