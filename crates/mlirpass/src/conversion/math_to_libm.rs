use alloc::vec::Vec;

use mlirformat::{arith, math, FloatKind, Type};
use crate::patterns;

use crate::patterns::{vshape, zeros, VectorBuild};
use crate::{ConversionPatterns, ConversionRewriter as Cr, Libm, Lowering, OpId, ValueId};

pub struct MathToLibm;

#[patterns(extra = Self::reshape)]
#[map(math::AbsF => "fabsf,fabs", via = Self::math)]
#[map(math::AcosOp => "acosf,acos", via = Self::math)]
#[map(math::AcoshOp => "acoshf,acosh", via = Self::math)]
#[map(math::AsinOp => "asinf,asin", via = Self::math)]
#[map(math::AsinhOp => "asinhf,asinh", via = Self::math)]
#[map(math::Atan2Op => "atan2f,atan2", via = Self::math)]
#[map(math::AtanOp => "atanf,atan", via = Self::math)]
#[map(math::AtanhOp => "atanhf,atanh", via = Self::math)]
#[map(math::CbrtOp => "cbrtf,cbrt", via = Self::math)]
#[map(math::CeilOp => "ceilf,ceil", via = Self::math)]
#[map(math::CosOp => "cosf,cos", via = Self::math)]
#[map(math::CoshOp => "coshf,cosh", via = Self::math)]
#[map(math::ErfOp => "erff,erf", via = Self::math)]
#[map(math::ErfcOp => "erfcf,erfc", via = Self::math)]
#[map(math::ExpOp => "expf,exp", via = Self::math)]
#[map(math::Exp2Op => "exp2f,exp2", via = Self::math)]
#[map(math::ExpM1Op => "expm1f,expm1", via = Self::math)]
#[map(math::FloorOp => "floorf,floor", via = Self::math)]
#[map(math::FmaOp => "fmaf,fma", via = Self::math)]
#[map(math::LogOp => "logf,log", via = Self::math)]
#[map(math::Log2Op => "log2f,log2", via = Self::math)]
#[map(math::Log10Op => "log10f,log10", via = Self::math)]
#[map(math::Log1pOp => "log1pf,log1p", via = Self::math)]
#[map(math::PowFOp => "powf,pow", via = Self::math)]
#[map(math::RoundEvenOp => "roundevenf,roundeven", via = Self::math)]
#[map(math::RoundOp => "roundf,round", via = Self::math)]
#[map(math::SinOp => "sinf,sin", via = Self::math)]
#[map(math::SinhOp => "sinhf,sinh", via = Self::math)]
#[map(math::SqrtOp => "sqrtf,sqrt", via = Self::math)]
#[map(math::RsqrtOp => "rsqrtf,rsqrt", via = Self::math)]
#[map(math::TanOp => "tanf,tan", via = Self::math)]
#[map(math::TanhOp => "tanhf,tanh", via = Self::math)]
#[map(math::TruncOp => "truncf,trunc", via = Self::math)]
impl MathToLibm {
    fn math(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], to: &str) -> bool {
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        Libm::call(cr, op, to, Libm::float(&ty), true)
    }

    fn reshape(p: &mut ConversionPatterns<'_>) {
        for root in Self::roots() {
            p.add(Lowering { name: "unroll", root: Some(root), benefit: 1, f: Self::unroll });
            p.add(Lowering { name: "promote", root: Some(root), benefit: 1, f: Self::promote });
        }
    }

    fn unroll(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>]) -> bool {
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.owned();
        let Some((shape, _)) = vshape(&ty) else { return false };
        let elem = crate::patterns::elem(&ty).clone();
        let mut result = cr.constant(zeros(&ty), ty.clone());
        let operands = cr.rw.body[op].operands();
        let count: i64 = shape.iter().product();
        for linear in 0..count {
            let mut pos = Vec::new();
            let mut rest = linear;
            for (i, _) in shape.iter().enumerate() {
                let stride: i64 = shape[i + 1..].iter().product();
                pos.push(rest / stride);
                rest %= stride;
            }
            let scalars: Vec<ValueId> = operands.iter().map(|v| cr.vextract_(*v, &pos)).collect();
            let s = cr.rw.remake(op, &scalars, core::slice::from_ref(&elem));
            let s = cr.rw.body[s].results[0];
            result = cr.vinsert(s, result, &pos);
        }
        cr.replace_values(op, &[result]);
        true
    }

    fn promote(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>]) -> bool {
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.owned();
        if !matches!(ty, Type::Float(FloatKind::F16 | FloatKind::BF16)) {
            return false;
        }
        let f32 = Type::Float(FloatKind::F32);
        let operands = cr.rw.body[op].operands();
        cr.rw.set_before(op);
        let ext: Vec<ValueId> = operands.iter().map(|v| cr.emit(arith::ExtF { input: *v, in_ty: ty.clone(), out: f32.clone(), ..Default::default() })).collect();
        let r = cr.rw.remake(op, &ext, core::slice::from_ref(&f32));
        let r = cr.rw.body[r].results[0];
        cr.replace_by(op, arith::TruncF { input: r, in_ty: f32, out: ty, ..Default::default() });
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/math/convert_math_to_libm.rs, to port onto SSA<O> ----

use crate::{MathToLibm};
use mlirformat::Error;
use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("convert-math-to-libm", on = "builtin.module")]
pub fn convert_math_to_libm<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    MathToLibm::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.legal_dialect("arith").legal_dialect("builtin").legal_dialect("func").legal_dialect("vector").illegal_dialect("math");
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
