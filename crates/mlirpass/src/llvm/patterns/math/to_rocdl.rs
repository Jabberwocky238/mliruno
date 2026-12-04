use alloc::vec::Vec;
use mlirformat::{arith, math};

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, FloatKind, Type};

use crate::patterns;
use crate::{AmdChipset, ConversionRewriter, Fmf, LibFns, OpId, ValueId};
use crate::prelude::*;
use mlirformat::rocdl;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MathRocdlOptions {
    pub chipset: Option<AmdChipset>,
}

pub struct MathToRocdl;

#[patterns(converter, options = MathRocdlOptions)]
impl MathToRocdl {
    #[convert(mlirformat::math::AcosOp, mlirformat::math::AcoshOp, mlirformat::math::AsinOp, mlirformat::math::AsinhOp, mlirformat::math::AtanOp, mlirformat::math::AtanhOp, mlirformat::math::Atan2Op, mlirformat::math::CbrtOp, mlirformat::math::CeilOp, mlirformat::math::CosOp, mlirformat::math::CoshOp, mlirformat::math::SinhOp, mlirformat::math::ExpOp, mlirformat::math::Exp2Op, mlirformat::math::ExpM1Op, mlirformat::math::FloorOp, mlirformat::math::LogOp, mlirformat::math::Log10Op, mlirformat::math::Log1pOp, mlirformat::math::Log2Op, mlirformat::math::PowFOp, mlirformat::math::RsqrtOp, mlirformat::math::SinOp, mlirformat::math::TanhOp, mlirformat::math::TanOp, mlirformat::math::ErfOp, mlirformat::math::ErfcOp, mlirformat::math::FPowIOp, mlirformat::arith::RemF)]
    fn scalarize_ocml(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions) -> bool {
        let ops: Vec<ValueId> = operands.iter().flatten().copied().collect();
        cr.scalarize(op, &ops)
    }

    #[convert(math::AcosOp)]
    fn ocml_acos<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::AcosOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_acos_f32", "__ocml_acos_f64", "__ocml_acos_f16"), x.fastmath.as_ref())
    }

    #[convert(math::AcoshOp)]
    fn ocml_acosh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::AcoshOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_acosh_f32", "__ocml_acosh_f64", "__ocml_acosh_f16"), x.fastmath.as_ref())
    }

    #[convert(math::AsinOp)]
    fn ocml_asin<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::AsinOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_asin_f32", "__ocml_asin_f64", "__ocml_asin_f16"), x.fastmath.as_ref())
    }

    #[convert(math::AsinhOp)]
    fn ocml_asinh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::AsinhOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_asinh_f32", "__ocml_asinh_f64", "__ocml_asinh_f16"), x.fastmath.as_ref())
    }

    #[convert(math::AtanOp)]
    fn ocml_atan<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::AtanOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_atan_f32", "__ocml_atan_f64", "__ocml_atan_f16"), x.fastmath.as_ref())
    }

    #[convert(math::AtanhOp)]
    fn ocml_atanh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::AtanhOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_atanh_f32", "__ocml_atanh_f64", "__ocml_atanh_f16"), x.fastmath.as_ref())
    }

    #[convert(math::Atan2Op)]
    fn ocml_atan2<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::Atan2Op<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_atan2_f32", "__ocml_atan2_f64", "__ocml_atan2_f16"), x.fastmath.as_ref())
    }

    #[convert(math::CbrtOp)]
    fn ocml_cbrt<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::CbrtOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_cbrt_f32", "__ocml_cbrt_f64", "__ocml_cbrt_f16"), x.fastmath.as_ref())
    }

    #[convert(math::CeilOp)]
    fn ocml_ceil<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::CeilOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_ceil_f32", "__ocml_ceil_f64", "__ocml_ceil_f16"), x.fastmath.as_ref())
    }

    #[convert(math::CosOp)]
    fn ocml_cos<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::CosOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_cos_f32", "__ocml_cos_f64", "__ocml_cos_f16"), x.fastmath.as_ref())
    }

    #[convert(math::CoshOp)]
    fn ocml_cosh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::CoshOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_cosh_f32", "__ocml_cosh_f64", "__ocml_cosh_f16"), x.fastmath.as_ref())
    }

    #[convert(math::SinhOp)]
    fn ocml_sinh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::SinhOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_sinh_f32", "__ocml_sinh_f64", "__ocml_sinh_f16"), x.fastmath.as_ref())
    }

    #[convert(math::ExpOp)]
    fn ocml_exp<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::ExpOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("", "__ocml_exp_f64", "__ocml_exp_f16"), x.fastmath.as_ref())
    }

    #[convert(math::Exp2Op)]
    fn ocml_exp2<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::Exp2Op<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_exp2_f32", "__ocml_exp2_f64", "__ocml_exp2_f16"), x.fastmath.as_ref())
    }

    #[convert(math::ExpM1Op)]
    fn ocml_expm1<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::ExpM1Op<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_expm1_f32", "__ocml_expm1_f64", "__ocml_expm1_f16"), x.fastmath.as_ref())
    }

    #[convert(math::FloorOp)]
    fn ocml_floor<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::FloorOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_floor_f32", "__ocml_floor_f64", "__ocml_floor_f16"), x.fastmath.as_ref())
    }

    #[convert(math::LogOp)]
    fn ocml_log<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::LogOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("", "__ocml_log_f64", "__ocml_log_f16"), x.fastmath.as_ref())
    }

    #[convert(math::Log10Op)]
    fn ocml_log10<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::Log10Op<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_log10_f32", "__ocml_log10_f64", "__ocml_log10_f16"), x.fastmath.as_ref())
    }

    #[convert(math::Log1pOp)]
    fn ocml_log1p<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::Log1pOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_log1p_f32", "__ocml_log1p_f64", "__ocml_log1p_f16"), x.fastmath.as_ref())
    }

    #[convert(math::Log2Op)]
    fn ocml_log2<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::Log2Op<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_log2_f32", "__ocml_log2_f64", "__ocml_log2_f16"), x.fastmath.as_ref())
    }

    #[convert(math::PowFOp)]
    fn ocml_powf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::PowFOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_pow_f32", "__ocml_pow_f64", "__ocml_pow_f16"), x.fastmath.as_ref())
    }

    #[convert(math::RsqrtOp)]
    fn ocml_rsqrt<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::RsqrtOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_rsqrt_f32", "__ocml_rsqrt_f64", "__ocml_rsqrt_f16"), x.fastmath.as_ref())
    }

    #[convert(math::SinOp)]
    fn ocml_sin<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::SinOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_sin_f32", "__ocml_sin_f64", "__ocml_sin_f16"), x.fastmath.as_ref())
    }

    #[convert(math::TanhOp)]
    fn ocml_tanh<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::TanhOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_tanh_f32", "__ocml_tanh_f64", "__ocml_tanh_f16"), x.fastmath.as_ref())
    }

    #[convert(math::TanOp)]
    fn ocml_tan<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::TanOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_tan_f32", "__ocml_tan_f64", "__ocml_tan_f16"), x.fastmath.as_ref())
    }

    #[convert(math::ErfOp)]
    fn ocml_erf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::ErfOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_erf_f32", "__ocml_erf_f64", "__ocml_erf_f16"), x.fastmath.as_ref())
    }

    #[convert(math::ErfcOp)]
    fn ocml_erfc<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::ErfcOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_erfc_f32", "__ocml_erfc_f64", "__ocml_erfc_f16"), x.fastmath.as_ref())
    }

    #[convert(math::FPowIOp)]
    fn ocml_fpowi<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: math::FPowIOp<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_pown_f32", "__ocml_pown_f64", "__ocml_pown_f16"), x.fastmath.as_ref())
    }

    #[convert(arith::RemF)]
    fn ocml_remf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: MathRocdlOptions, x: arith::RemF<'a>) -> bool {
        Self::ocml(cr, op, operands, &LibFns::half("__ocml_fmod_f32", "__ocml_fmod_f64", "__ocml_fmod_f16"), x.fastmath.as_ref())
    }

    fn ocml(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], fns: &LibFns, fastmath: Option<&Attribute<'_>>) -> bool {
        let ops: Vec<ValueId> = operands.iter().flatten().copied().collect();
        cr.lib_call(op, &ops, fns, Fmf::from(fastmath).afn())
    }

    #[convert(math::ClampFOp)]
    fn clampf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: MathRocdlOptions, _: math::ClampFOp<'a>) -> bool {
        if o.chipset.is_none_or(|c| c.major < 9) {
            return false;
        }
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        if !matches!(ty.element_type(), Type::Float(FloatKind::F16 | FloatKind::F32)) {
            return false;
        }
        let Some(res) = cr.converted(&ty) else { return false };
        let ops: Vec<ValueId> = operands.iter().flatten().copied().collect();
        if matches!(LlvmType::try_from(&res), Ok(LlvmType::Array(..))) {
            cr.rw.set_before(op);
            return cr.unroll_vectors(op, &ops, |cr, t, pieces| { let o_: &[ValueId] = pieces; cr.emit(rocdl::FMed3Op { src0: o_[0], src1: o_[1], src2: o_[2], res: t, ..Default::default() }) });
        }
        let orig = cr.rw.body[op].operands().clone();
        cr.replace_by(op, rocdl::FMed3Op { src0: orig[0], src1: orig[1], src2: orig[2], res: ty, ..Default::default() });
        true
    }
}

impl MathRocdlOptions {
    pub fn new(chipset: Option<AmdChipset>) -> Self {
        Self { chipset }
    }
}
