use alloc::vec::Vec;

use mlirformat::{ApFloat, Attribute, Const, FloatKind, Scalar, Type};

use crate::patterns;
use crate::{ConversionRewriter, Libm, OpId, ValueId};
use mlirformat::{arith, complex};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ComplexToRocdlLibCalls;

#[patterns]
impl ComplexToRocdlLibCalls {
    #[convert(complex::AbsOp)]
    fn abs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::AbsOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_cabs_f32,__ocml_cabs_f64")
    }

    #[convert(complex::CosOp)]
    fn cos<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::CosOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_ccos_f32,__ocml_ccos_f64")
    }

    #[convert(complex::ExpOp)]
    fn exp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::ExpOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_cexp_f32,__ocml_cexp_f64")
    }

    #[convert(complex::LogOp)]
    fn log<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::LogOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_clog_f32,__ocml_clog_f64")
    }

    #[convert(complex::SinOp)]
    fn sin<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::SinOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_csin_f32,__ocml_csin_f64")
    }

    #[convert(complex::SqrtOp)]
    fn sqrt<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::SqrtOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_csqrt_f32,__ocml_csqrt_f64")
    }

    #[convert(complex::TanOp)]
    fn tan<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::TanOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_ctan_f32,__ocml_ctan_f64")
    }

    #[convert(complex::TanhOp)]
    fn tanh<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: complex::TanhOp<'a>) -> bool {
        Self::library_call(cr, op, "__ocml_ctanh_f32,__ocml_ctanh_f64")
    }

    /// `op` as a call of the OCML function `fns` names (f32, f64)
    fn library_call(cr: &mut Cr<'_, '_, '_>, op: OpId, fns: &str) -> bool {
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let elem = match &ty {
            Type::Complex(e) => (**e).clone(),
            t => t.clone(),
        };
        Libm::call(cr, op, fns, Libm::float(&elem), false)
    }

    #[convert(complex::PowOp)]
    fn pow<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], p: complex::PowOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let (lhs, rhs) = (b[op].operands()[0], b[op].operands()[1]);
        let ty = b[b[op].results[0]].ty.clone();
        let fm = p.fastmath;
        cr.rw.set_before(op);
        let log = cr.emit(complex::LogOp { complex: lhs, fastmath: fm.clone(), ty: ty.clone(), ..Default::default() });
        let mul = cr.emit(complex::MulOp { lhs: rhs, rhs: log, fastmath: fm.clone(), result: ty.clone(), ..Default::default() });
        let exp = cr.emit(complex::ExpOp { complex: mul, fastmath: fm, ty, ..Default::default() });
        cr.replace(op, alloc::vec![alloc::vec![exp]]);
        true
    }

    #[convert(complex::PowiOp)]
    fn powi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], p: complex::PowiOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let (lhs, rhs) = (b[op].operands()[0], b[op].operands()[1]);
        let ty = b[b[op].results[0]].ty.clone();
        let Type::Complex(elem) = ty.element_type().clone() else { return false };
        let elem = (*elem).clone();
        let Type::Float(k) = elem else { return false };
        let rhs_ty = b[rhs].ty.clone();
        let exp_ty = match &rhs_ty {
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { elem: elem.clone().into(), ..*s.clone() })),
            _ => elem.clone(),
        };
        let fm = p.fastmath;
        cr.rw.set_before(op);
        let real = cr.emit(arith::SIToFP { input: rhs, in_ty: cr.ty(rhs), out: exp_ty.clone(), ..Default::default() });
        let zero = Scalar::Float(ApFloat::from_f64(k, 0.0).unwrap_or_else(|| ApFloat::from_f64(FloatKind::F32, 0.0).expect("f32")));
        let value: Attribute<'_> = if matches!(exp_ty, Type::Shaped(_)) { Const::splat(zero, exp_ty.clone()).into() } else { Const::scalar(zero, exp_ty.clone()).into() };
        let imag = cr.emit(arith::Constant { value, result: exp_ty, ..Default::default() });
        let lhs_ty = cr.rw.body[lhs].ty.clone();
        let exponent = cr.emit(complex::CreateOp { real, imaginary: imag, elem: cr.ty(real), complex: lhs_ty, ..Default::default() });
        cr.replace_by(op, complex::PowOp { lhs, rhs: exponent, fastmath: fm, result: ty, ..Default::default() });
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/complex/convert_complex_to_rocdl_library_calls.rs, to port onto SSA<O> ----

use mlirformat::Error;

use crate::pass;
use crate::{Body, ComplexToRocdlLibCalls, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

/// The ops the conversion makes illegal
fn illegal() -> [core::any::TypeId; 10] {
    [crate::op_key!(mlirformat::complex::AbsOp), crate::op_key!(mlirformat::complex::CosOp), crate::op_key!(mlirformat::complex::ExpOp), crate::op_key!(mlirformat::complex::LogOp), crate::op_key!(mlirformat::complex::PowOp), crate::op_key!(mlirformat::complex::PowiOp), crate::op_key!(mlirformat::complex::SinOp), crate::op_key!(mlirformat::complex::SqrtOp), crate::op_key!(mlirformat::complex::TanOp), crate::op_key!(mlirformat::complex::TanhOp)]
}

#[pass("convert-complex-to-rocdl-library-calls", on = "builtin.module")]
pub fn convert_complex_to_rocdl_library_calls<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    ComplexToRocdlLibCalls::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.legal_dialect("arith").legal_dialect("func");
    target.op(crate::op_key!(mlirformat::complex::CreateOp), crate::Action::Legal).op(crate::op_key!(mlirformat::complex::MulOp), crate::Action::Legal);
    for o in illegal() {
        target.illegal_op(o);
    }
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
