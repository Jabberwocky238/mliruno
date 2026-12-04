use alloc::vec::Vec;

use mlirformat::{ApFloat, ApInt, Dim, Scalar, ShapedKind, Type};

use crate::patterns;

use crate::{ArithSpirvOptions, ArithToSpirv, ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{math, spirv};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct MathToSpirv;

#[derive(Debug, Clone, Copy, Default)]
pub struct MathSpirvOptions {
    pub shader: bool,
}

impl MathToSpirv {
    fn supported(t: &Type<'_>) -> bool {
        let scalar = |t: &Type<'_>| matches!(t, Type::Integer { .. } | Type::Index | Type::Float(_));
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => scalar(&s.elem) && matches!(s.shape.as_deref(), Some([Dim::Static(_)])),
            t => scalar(t),
        }
    }

    fn checked(cr: &Cr<'_, '_, '_>, op: OpId) -> bool {
        let b = &cr.rw.body;
        b[op].operands().iter().chain(&b[op].results).all(|v| Self::supported(&b[*v].ty))
    }

    fn result_ty<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Option<Type<'a>> {
        let r = cr.rw.body[op].results[0];
        cr.converted(&cr.rw.body[r].ty.clone())
    }

    fn op<'a>(cr: &mut Cr<'_, 'a, '_>, ops: &[ValueId], ty: &Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId {
        cr.emit_box(to.make(&cr.rw.body, &ops, ty.clone()))
    }

    fn float<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>, f: impl Fn(mlirformat::FloatKind) -> ApFloat) -> ValueId {
        let attr = ArithToSpirv::splat(ty, |e| match e {
            Type::Float(k) => Scalar::Float(f(*k)),
            _ => unreachable!("a float type"),
        });
        cr.spirv_const(ty.clone(), attr)
    }

    fn elementwise<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: MathSpirvOptions) -> bool {
        Self::checked(cr, op) && ArithToSpirv::elementwise(cr, op, operands, to, ArithSpirvOptions { no_wrap: false, emulate_floats: true })
    }

    fn expm1<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], exp: crate::convert::from_operands::MapTarget<'a>) -> bool {
        let Some([x]) = Cr::one_to_one(operands).map(|o| <[ValueId; 1]>::try_from(o).ok()).flatten() else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let e = Self::op(cr, &[x], &ty, exp);
        let one = cr.spirv_int_like(&ty, 1);
        cr.replace_by(op, spirv::FSubOp { operand1: e, operand2: one, result: ty, ..Default::default() });
        true
    }

    fn log1p<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], log: crate::convert::from_operands::MapTarget<'a>) -> bool {
        let Some([x]) = Cr::one_to_one(operands).map(|o| <[ValueId; 1]>::try_from(o).ok()).flatten() else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let one = cr.spirv_int_like(&ty, 1);
        let sum = Self::op(cr, &[one, x], &ty, crate::map_target!(spirv::FAddOp));
        let new = log.make(&cr.rw.body, &[sum], ty);
        cr.replace_box(op, new);
        true
    }

    fn sincos<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], sin: crate::convert::from_operands::MapTarget<'a>, cos: crate::convert::from_operands::MapTarget<'a>) -> bool {
        let Some([x]) = Cr::one_to_one(operands).map(|o| <[ValueId; 1]>::try_from(o).ok()).flatten() else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = cr.converted(&cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone()) else { return false };
        let s = Self::op(cr, &[x], &ty, sin);
        let c = Self::op(cr, &[x], &ty, cos);
        cr.replace_values(op, &[s, c]);
        true
    }

    fn odd_mask(cr: &Cr<'_, '_, '_>, v: ValueId) -> Option<Vec<bool>> {
        let b = &cr.rw.body;
        let d = b.def_op(v).filter(|d| b.has(*d, mlirformat::Trait::ConstantLike))?;
        let c = mlirformat::Const::try_from(&b.constant_of(v)?).ok()?;
        let _ = d;
        c.values.iter().map(|x| match x {
            Scalar::Float(f) => {
                let f = f.to_f64();
                (f.is_finite() && libm::trunc(f) == f).then(|| (f as i64) & 1 == 1)
            }
            _ => None,
        }).collect()
    }

    fn log10<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], log: crate::convert::from_operands::MapTarget<'a>) -> bool {
        const LOG10_RECIPROCAL: f64 = 0.4342944819032518276511289189166050822943970058036665661144537832;
        let Some([x]) = Cr::one_to_one(operands).map(|o| <[ValueId; 1]>::try_from(o).ok()).flatten() else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let c = Self::float(cr, &ty, |k| ApFloat::from_f64(k, LOG10_RECIPROCAL).expect("a float"));
        let l = Self::op(cr, &[x], &ty, log);
        cr.replace_by(op, spirv::FMulOp { operand1: l, operand2: c, result: ty, ..Default::default() });
        true
    }
}

#[patterns(converter, options = MathSpirvOptions)]
#[map(math::CtPopOp => spirv::BitCountOp, via = Self::elementwise)]
#[map(math::IsInfOp => spirv::IsInfOp, via = Self::elementwise)]
#[map(math::IsNaNOp => spirv::IsNanOp, via = Self::elementwise)]
#[map(math::IsFiniteOp => spirv::IsFiniteOp, via = Self::elementwise)]
#[map(math::IsNormalOp => spirv::IsNormalOp, via = Self::elementwise)]
#[map(math::AbsF => spirv::GLFAbsOp, via = Self::elementwise)]
#[map(math::AbsIOp => spirv::GLSAbsOp, via = Self::elementwise)]
#[map(math::AtanOp => spirv::GLAtanOp, via = Self::elementwise)]
#[map(math::Atan2Op => spirv::GLAtan2Op, via = Self::elementwise)]
#[map(math::CeilOp => spirv::GLCeilOp, via = Self::elementwise)]
#[map(math::ClampFOp => spirv::GLFClampOp, via = Self::elementwise)]
#[map(math::CosOp => spirv::GLCosOp, via = Self::elementwise)]
#[map(math::ExpOp => spirv::GLExpOp, via = Self::elementwise)]
#[map(math::Exp2Op => spirv::GLExp2Op, via = Self::elementwise)]
#[map(math::FloorOp => spirv::GLFloorOp, via = Self::elementwise)]
#[map(math::FmaOp => spirv::GLFmaOp, via = Self::elementwise)]
#[map(math::LogOp => spirv::GLLogOp, via = Self::elementwise)]
#[map(math::Log2Op => spirv::GLLog2Op, via = Self::elementwise)]
#[map(math::RoundEvenOp => spirv::GLRoundEvenOp, via = Self::elementwise)]
#[map(math::RsqrtOp => spirv::GLInverseSqrtOp, via = Self::elementwise)]
#[map(math::SinOp => spirv::GLSinOp, via = Self::elementwise)]
#[map(math::SqrtOp => spirv::GLSqrtOp, via = Self::elementwise)]
#[map(math::TanhOp => spirv::GLTanhOp, via = Self::elementwise)]
#[map(math::TanOp => spirv::GLTanOp, via = Self::elementwise)]
#[map(math::TruncOp => spirv::GLTruncOp, via = Self::elementwise)]
#[map(math::AsinOp => spirv::GLAsinOp, via = Self::elementwise)]
#[map(math::AcosOp => spirv::GLAcosOp, via = Self::elementwise)]
#[map(math::SinhOp => spirv::GLSinhOp, via = Self::elementwise)]
#[map(math::CoshOp => spirv::GLCoshOp, via = Self::elementwise)]
#[map(math::AsinhOp => spirv::GLAsinhOp, via = Self::elementwise)]
#[map(math::AcoshOp => spirv::GLAcoshOp, via = Self::elementwise)]
#[map(math::AtanhOp => spirv::GLAtanhOp, via = Self::elementwise)]
#[map(math::AbsF => spirv::CLFAbsOp, via = Self::elementwise)]
#[map(math::AbsIOp => spirv::CLSAbsOp, via = Self::elementwise)]
#[map(math::CountLeadingZerosOp => spirv::CLClzOp, via = Self::elementwise)]
#[map(math::AtanOp => spirv::CLAtanOp, via = Self::elementwise)]
#[map(math::Atan2Op => spirv::CLAtan2Op, via = Self::elementwise)]
#[map(math::CbrtOp => spirv::CLCbrtOp, via = Self::elementwise)]
#[map(math::CeilOp => spirv::CLCeilOp, via = Self::elementwise)]
#[map(math::CosOp => spirv::CLCosOp, via = Self::elementwise)]
#[map(math::ErfOp => spirv::CLErfOp, via = Self::elementwise)]
#[map(math::ErfcOp => spirv::CLErfcOp, via = Self::elementwise)]
#[map(math::ExpOp => spirv::CLExpOp, via = Self::elementwise)]
#[map(math::Exp2Op => spirv::CLExp2Op, via = Self::elementwise)]
#[map(math::FloorOp => spirv::CLFloorOp, via = Self::elementwise)]
#[map(math::FmaOp => spirv::CLFmaOp, via = Self::elementwise)]
#[map(math::LogOp => spirv::CLLogOp, via = Self::elementwise)]
#[map(math::Log2Op => spirv::CLLog2Op, via = Self::elementwise)]
#[map(math::Log10Op => spirv::CLLog10Op, via = Self::elementwise)]
#[map(math::PowFOp => spirv::CLPowOp, via = Self::elementwise)]
#[map(math::RoundEvenOp => spirv::CLRintOp, via = Self::elementwise)]
#[map(math::RoundOp => spirv::CLRoundOp, via = Self::elementwise)]
#[map(math::RsqrtOp => spirv::CLRsqrtOp, via = Self::elementwise)]
#[map(math::SinOp => spirv::CLSinOp, via = Self::elementwise)]
#[map(math::SqrtOp => spirv::CLSqrtOp, via = Self::elementwise)]
#[map(math::TanhOp => spirv::CLTanhOp, via = Self::elementwise)]
#[map(math::TanOp => spirv::CLTanOp, via = Self::elementwise)]
#[map(math::TruncOp => spirv::CLTruncOp, via = Self::elementwise)]
#[map(math::AsinOp => spirv::CLAsinOp, via = Self::elementwise)]
#[map(math::AcosOp => spirv::CLAcosOp, via = Self::elementwise)]
#[map(math::SinhOp => spirv::CLSinhOp, via = Self::elementwise)]
#[map(math::CoshOp => spirv::CLCoshOp, via = Self::elementwise)]
#[map(math::AsinhOp => spirv::CLAsinhOp, via = Self::elementwise)]
#[map(math::AcoshOp => spirv::CLAcoshOp, via = Self::elementwise)]
#[map(math::AtanhOp => spirv::CLAtanhOp, via = Self::elementwise)]
impl MathToSpirv {
    #[convert(math::CopySignOp)]
    fn copysign<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::CopySignOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let r = cr.rw.body[op].results[0];
        let Type::Float(k) = cr.rw.body[r].ty.element_type().clone() else { return false };
        let Some(bits) = Type::Float(k).bit_width() else { return false };
        let mut int = Type::int(bits);
        let sign_bit = 1u128 << (bits - 1);
        let mut sign = cr.spirv_const(int.clone(), mlirformat::Const::int(ApInt::from_bits(bits, sign_bit), int.clone()).into());
        let mut value = cr.spirv_const(int.clone(), mlirformat::Const::int(ApInt::from_bits(bits, sign_bit - 1), int.clone()).into());
        if let Type::Shaped(s) = &ty {
            let n = ty.element_count().unwrap_or(1);
            int = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { elem: int.into(), ..*s.clone() }));
            sign = Self::op(cr, &alloc::vec![sign; n], &int, crate::map_target!(spirv::CompositeConstructOp));
            value = Self::op(cr, &alloc::vec![value; n], &int, crate::map_target!(spirv::CompositeConstructOp));
        }
        let lhs = Self::op(cr, &[ops[0]], &int, crate::map_target!(spirv::BitcastOp));
        let rhs = Self::op(cr, &[ops[1]], &int, crate::map_target!(spirv::BitcastOp));
        let v = Self::op(cr, &[lhs, value], &int, crate::map_target!(spirv::BitwiseAndOp));
        let s = Self::op(cr, &[rhs, sign], &int, crate::map_target!(spirv::BitwiseAndOp));
        let res = Self::op(cr, &[v, s], &int, crate::map_target!(spirv::BitwiseOrOp));
        cr.replace_by(op, spirv::BitcastOp { operand: res, operand_ty: cr.ty(res), result: ty, ..Default::default() });
        true
    }

    #[convert(math::CountLeadingZerosOp)]
    fn ctlz<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathSpirvOptions, _: math::CountLeadingZerosOp<'a>) -> bool {
        if !o.shader {
            return false;
        }
        let Some([x]) = Cr::one_to_one(operands).map(|o| <[ValueId; 1]>::try_from(o).ok()).flatten() else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        if ty.element_type().bit_width() != Some(32) || !matches!(ty.element_type(), Type::Integer { .. }) {
            return false;
        }
        let (v1, v31, v32) = (cr.spirv_int_like(&ty, 1), cr.spirv_int_like(&ty, 31), cr.spirv_int_like(&ty, 32));
        let msb = Self::op(cr, &[x], &ty, crate::map_target!(spirv::GLFindUMsbOp));
        let sub_msb = Self::op(cr, &[v31, msb], &ty, crate::map_target!(spirv::ISubOp));
        let sub_input = Self::op(cr, &[v32, x], &ty, crate::map_target!(spirv::ISubOp));
        let cmp = Self::op(cr, &[x, v1], &ty.with_element(Type::I1), crate::map_target!(spirv::ULessThanEqualOp));
        cr.replace_by(op, spirv::SelectOp { condition: cmp, true_value: sub_input, false_value: sub_msb, condition_ty: cr.ty(cmp), result: ty, ..Default::default() });
        true
    }

    #[convert(math::Log1pOp)]
    fn log1p_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::Log1pOp<'a>) -> bool {
        Self::log1p(cr, op, operands, crate::map_target!(spirv::GLLogOp))
    }

    #[convert(math::Log10Op)]
    fn log10_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::Log10Op<'a>) -> bool {
        Self::log10(cr, op, operands, crate::map_target!(spirv::GLLogOp))
    }

    #[convert(math::CountTrailingZerosOp)]
    fn cttz<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::CountTrailingZerosOp<'a>) -> bool {
        let Some([x]) = Cr::one_to_one(operands).map(|o| <[ValueId; 1]>::try_from(o).ok()).flatten() else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        if ty.element_type().bit_width() != Some(32) || !matches!(ty.element_type(), Type::Integer { .. }) {
            return false;
        }
        let (v0, v32) = (cr.spirv_int_like(&ty, 0), cr.spirv_int_like(&ty, 32));
        let lsb = Self::op(cr, &[x], &ty, crate::map_target!(spirv::GLFindILsbOp));
        let zero = Self::op(cr, &[x, v0], &ty.with_element(Type::I1), crate::map_target!(spirv::IEqualOp));
        cr.replace_by(op, spirv::SelectOp { condition: zero, true_value: v32, false_value: lsb, condition_ty: cr.ty(zero), result: ty, ..Default::default() });
        true
    }

    #[convert(math::FPowIOp)]
    fn fpowi_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::FPowIOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        let (base, power) = (ops[0], ops[1]);
        let bools = ty.with_element(Type::I1);
        let exp = Self::op(cr, &[power], &ty, crate::map_target!(spirv::ConvertSToFOp));
        let abs = Self::op(cr, &[base], &ty, crate::map_target!(spirv::GLFAbsOp));
        let pow = Self::op(cr, &[abs, exp], &ty, crate::map_target!(spirv::GLPowOp));
        let zero = cr.spirv_int_like(&ty, 0);
        let less = Self::op(cr, &[base, zero], &bools, crate::map_target!(spirv::FOrdLessThanOp));
        let pt = cr.rw.body[power].ty.clone();
        let one = cr.spirv_int_like(&pt, 1);
        let low = Self::op(cr, &[power, one], &pt, crate::map_target!(spirv::BitwiseAndOp));
        let odd = Self::op(cr, &[low, one], &bools, crate::map_target!(spirv::IEqualOp));
        let negate = Self::op(cr, &[less, odd], &bools, crate::map_target!(spirv::LogicalAndOp));
        let neg = Self::op(cr, &[pow], &ty, crate::map_target!(spirv::FNegateOp));
        cr.replace_by(op, spirv::SelectOp { condition: negate, true_value: neg, false_value: pow, condition_ty: cr.ty(negate), result: ty, ..Default::default() });
        true
    }

    #[convert(math::SincosOp)]
    fn sincos_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::SincosOp<'a>) -> bool {
        Self::sincos(cr, op, operands, crate::map_target!(spirv::GLSinOp), crate::map_target!(spirv::GLCosOp))
    }

    #[convert(math::ExpM1Op)]
    fn expm1_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::ExpM1Op<'a>) -> bool {
        Self::expm1(cr, op, operands, crate::map_target!(spirv::GLExpOp))
    }

    #[convert(math::PowFOp)]
    fn powf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::PowFOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(_) = Self::result_ty(cr, op) else { return false };
        let (lhs, rhs) = (ops[0], ops[1]);
        let ty = cr.rw.body[rhs].ty.clone();
        let Some(odd) = Self::odd_mask(cr, rhs) else {
            let log = Self::op(cr, &[lhs], &ty, crate::map_target!(spirv::GLLogOp));
            let mul = Self::op(cr, &[rhs, log], &ty, crate::map_target!(spirv::FMulOp));
            cr.replace_by(op, spirv::GLExpOp { operand: mul, result: ty, ..Default::default() });
            return true;
        };
        let abs = Self::op(cr, &[lhs], &ty, crate::map_target!(spirv::GLFAbsOp));
        let pow = Self::op(cr, &[abs, rhs], &ty, crate::map_target!(spirv::GLPowOp));
        if !odd.contains(&true) {
            cr.replace_values(op, &[pow]);
            return true;
        }
        let bools = ty.with_element(Type::I1);
        let zero = cr.spirv_int_like(&ty, 0);
        let less = Self::op(cr, &[lhs, zero], &bools, crate::map_target!(spirv::FOrdLessThanOp));
        let neg = Self::op(cr, &[pow], &ty, crate::map_target!(spirv::FNegateOp));
        let negate = if odd.iter().all(|o| *o == odd[0]) {
            less
        } else {
            let mask: mlirformat::Attribute<'_> = mlirformat::Const { ty: bools.clone(), values: odd.iter().map(|o| Scalar::Int(ApInt::new(1, i128::from(*o)))).collect(), elements: true }.into();
            let mask = cr.spirv_const(bools.clone(), mask);
            Self::op(cr, &[less, mask], &bools, crate::map_target!(spirv::LogicalAndOp))
        };
        cr.replace_by(op, spirv::SelectOp { condition: negate, true_value: neg, false_value: pow, condition_ty: cr.ty(negate), result: ty, ..Default::default() });
        true
    }

    #[convert(math::RoundOp)]
    fn round_gl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::RoundOp<'a>) -> bool {
        if !Self::checked(cr, op) {
            return false;
        }
        let Some([x]) = Cr::one_to_one(operands).map(|o| <[ValueId; 1]>::try_from(o).ok()).flatten() else { return false };
        let ty = cr.rw.body[x].ty.clone();
        let zero = cr.spirv_int_like(&ty, 0);
        let one = cr.spirv_int_like(&ty, 1);
        let half = Self::float(cr, &ty, |k| ApFloat::from_f64(k, 0.5).expect("a float"));
        let abs = Self::op(cr, &[x], &ty, crate::map_target!(spirv::GLFAbsOp));
        let floor = Self::op(cr, &[abs], &ty, crate::map_target!(spirv::GLFloorOp));
        let sub = Self::op(cr, &[abs, floor], &ty, crate::map_target!(spirv::FSubOp));
        let ge = Self::op(cr, &[sub, half], &ty.with_element(Type::I1), crate::map_target!(spirv::FOrdGreaterThanEqualOp));
        let sel = Self::op(cr, &[ge, one, zero], &ty, crate::map_target!(spirv::SelectOp));
        let add = Self::op(cr, &[floor, sel], &ty, crate::map_target!(spirv::FAddOp));
        cr.replace_by(op, math::CopySignOp { lhs: add, rhs: x, result: ty, ..Default::default() });
        true
    }

    #[convert(math::Log1pOp)]
    fn log1p_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::Log1pOp<'a>) -> bool {
        Self::log1p(cr, op, operands, crate::map_target!(spirv::CLLogOp))
    }

    #[convert(math::ExpM1Op)]
    fn expm1_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::ExpM1Op<'a>) -> bool {
        Self::expm1(cr, op, operands, crate::map_target!(spirv::CLExpOp))
    }

    #[convert(math::SincosOp)]
    fn sincos_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::SincosOp<'a>) -> bool {
        Self::sincos(cr, op, operands, crate::map_target!(spirv::CLSinOp), crate::map_target!(spirv::CLCosOp))
    }

    #[convert(math::FPowIOp)]
    fn fpowi_cl<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathSpirvOptions, _: math::FPowIOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::checked(cr, op) {
            return false;
        }
        let Some(ty) = Self::result_ty(cr, op) else { return false };
        cr.replace_by(op, spirv::CLPownOp { x: ops[0], y: ops[1], y_ty: cr.ty(ops[1]), result: ty, ..Default::default() });
        true
    }

}
