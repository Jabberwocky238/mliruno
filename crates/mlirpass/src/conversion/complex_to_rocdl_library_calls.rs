//! `convert-complex-to-rocdl-library-calls` (upstream `ComplexToROCDLLibraryCalls.cpp`): complex
//! ops of `complex<f32>` / `complex<f64>` calls of AMD's OCML (`__ocml_ccos_f32` ..), `complex.pow`
//! as `exp(rhs * log(lhs))` and `complex.powi` as `complex.pow` of a complex exponent first

use core::marker::PhantomData;

use alloc::vec::Vec;
use mlircontext::{ApFloat, Attribute, Const, Contains, OpId, Scalar, Type, SSA};
use mlirformat::{arith, complex, func};
use moremath::Executor;

use super::_libm;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the conversion looks at or makes
pub trait RocdlLibRegistry<'a>: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::Constant<'a>> + Contains<complex::CreateOp<'a>> + Contains<complex::MulOp<'a>> + Contains<complex::LogOp<'a>> + Contains<complex::ExpOp<'a>> + Contains<complex::PowOp<'a>> + Contains<complex::PowiOp<'a>> {}

impl<'a, O> RocdlLibRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::Constant<'a>> + Contains<complex::CreateOp<'a>> + Contains<complex::MulOp<'a>> + Contains<complex::LogOp<'a>> + Contains<complex::ExpOp<'a>> + Contains<complex::PowOp<'a>> + Contains<complex::PowiOp<'a>> {}

/// A complex op OCML has a function of: its f32 and f64 names
pub trait OcmlFn {
    const NAMES: &'static str;
    const PATTERN: &'static str;
}

impl OcmlFn for complex::AbsOp<'_> {
    const NAMES: &'static str = "__ocml_cabs_f32,__ocml_cabs_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.abs>";
}

impl OcmlFn for complex::CosOp<'_> {
    const NAMES: &'static str = "__ocml_ccos_f32,__ocml_ccos_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.cos>";
}

impl OcmlFn for complex::ExpOp<'_> {
    const NAMES: &'static str = "__ocml_cexp_f32,__ocml_cexp_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.exp>";
}

impl OcmlFn for complex::LogOp<'_> {
    const NAMES: &'static str = "__ocml_clog_f32,__ocml_clog_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.log>";
}

impl OcmlFn for complex::SinOp<'_> {
    const NAMES: &'static str = "__ocml_csin_f32,__ocml_csin_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.sin>";
}

impl OcmlFn for complex::SqrtOp<'_> {
    const NAMES: &'static str = "__ocml_csqrt_f32,__ocml_csqrt_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.sqrt>";
}

impl OcmlFn for complex::TanOp<'_> {
    const NAMES: &'static str = "__ocml_ctan_f32,__ocml_ctan_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.tan>";
}

impl OcmlFn for complex::TanhOp<'_> {
    const NAMES: &'static str = "__ocml_ctanh_f32,__ocml_ctanh_f64";
    const PATTERN: &'static str = "ComplexOpToROCDLLibraryCalls<complex.tanh>";
}

/// The op `T` a call of OCML, of the float its result is or is made of
pub struct ToOcmlCall<T>(PhantomData<T>);

impl<'a, O: RocdlLibRegistry<'a> + Contains<T>, T: OcmlFn> Pattern<'a, O> for ToOcmlCall<T> {
    const NAME: &'static str = T::PATTERN;

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let double = match b.value_type(b.result(op, 0)) {
            Type::Complex(e) => _libm::double(e),
            t => _libm::double(t),
        };
        _libm::call(rw, op, T::NAMES, double, false)
    }
}

/// `PowOpToROCDLLibraryCalls`: `exp(rhs * log(lhs))`
pub struct PowToLogMulExp;

impl<'a, O: RocdlLibRegistry<'a>> Pattern<'a, O> for PowToLogMulExp {
    const NAME: &'static str = "PowOpToROCDLLibraryCalls";

    fn matches(op: &O) -> bool {
        Contains::<complex::PowOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (lhs, rhs) = (b.operand(op, 0), b.operand(op, 1));
        let ty = b.value_type(b.result(op, 0)).clone();
        let fm = b.get::<complex::PowOp<'a>>(op).and_then(|p| p.fastmath.clone());
        rw.set_before(op);
        let log = rw.put(complex::LogOp { fastmath: fm.clone() }, complex::LogOp::state(complex::LogOpParts { complex: lhs, ty: ty.clone() }, Vec::new(), None));
        let mul = rw.put(complex::MulOp { fastmath: fm.clone() }, complex::MulOp::state(complex::MulOpParts { lhs: rhs, rhs: log, result: ty.clone() }, Vec::new(), None));
        let exp = rw.put(complex::ExpOp { fastmath: fm }, complex::ExpOp::state(complex::ExpOpParts { complex: mul, ty }, Vec::new(), None));
        rw.replace_op(op, &[exp]);
        true
    }
}

/// `PowiOpToROCDLLibraryCalls`: `complex.pow` of `complex(sitofp(rhs), 0)`
pub struct PowiToPow;

impl<'a, O: RocdlLibRegistry<'a>> Pattern<'a, O> for PowiToPow {
    const NAME: &'static str = "PowiOpToROCDLLibraryCalls";

    fn matches(op: &O) -> bool {
        Contains::<complex::PowiOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (lhs, rhs) = (b.operand(op, 0), b.operand(op, 1));
        let ty = b.value_type(b.result(op, 0)).clone();
        let Type::Complex(elem) = ty.element_type().clone() else { return false };
        let elem = (*elem).clone();
        let Type::Float(k) = elem else { return false };
        let rhs_ty = b.value_type(rhs).clone();
        let exp_ty = match &rhs_ty {
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(mlircontext::Shaped { elem: elem.clone().into(), ..*s.clone() })),
            _ => elem.clone(),
        };
        let lhs_ty = b.value_type(lhs).clone();
        let fm = b.get::<complex::PowiOp<'a>>(op).and_then(|p| p.fastmath.clone());
        let Some(zero) = ApFloat::from_f64(k, 0.0).map(Scalar::Float) else { return false };
        rw.set_before(op);
        let real = rw.put(arith::SIToFP::default(), arith::SIToFP::state(arith::SIToFPParts { input: rhs, in_ty: rhs_ty, out: exp_ty.clone() }, Vec::new(), None));
        let value: Attribute<'a> = if matches!(exp_ty, Type::Shaped(_)) { Const::splat(zero, exp_ty.clone()).into() } else { Const::scalar(zero, exp_ty.clone()).into() };
        let imag = rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: exp_ty.clone() }, Vec::new(), None));
        let exponent = rw.put(complex::CreateOp::default(), complex::CreateOp::state(complex::CreateOpParts { real, imaginary: imag, elem: exp_ty, complex: lhs_ty }, Vec::new(), None));
        rw.replace_with(op, complex::PowOp { fastmath: fm }, complex::PowOp::state(complex::PowOpParts { lhs, rhs: exponent, result: ty }, Vec::new(), None));
        true
    }
}

/// `convert-complex-to-rocdl-library-calls`, on a `builtin.module`: the ops it lowers illegal
pub struct ConvertComplexToRocdlLibraryCalls;

impl<'a, O: RocdlLibRegistry<'a> + Contains<complex::AbsOp<'a>> + Contains<complex::CosOp<'a>> + Contains<complex::SinOp<'a>> + Contains<complex::SqrtOp<'a>> + Contains<complex::TanOp<'a>> + Contains<complex::TanhOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for ConvertComplexToRocdlLibraryCalls {
    const NAME: &'static str = "convert-complex-to-rocdl-library-calls";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, (ToOcmlCall<complex::AbsOp<'a>>, (ToOcmlCall<complex::CosOp<'a>>, (ToOcmlCall<complex::ExpOp<'a>>, (ToOcmlCall<complex::LogOp<'a>>, (ToOcmlCall<complex::SinOp<'a>>, (ToOcmlCall<complex::SqrtOp<'a>>, (ToOcmlCall<complex::TanOp<'a>>, (ToOcmlCall<complex::TanhOp<'a>>, (PowToLogMulExp, (PowiToPow, ()))))))))))> = Selection::all();
        apply_partial_conversion::<O, _, (), (IsOp<complex::AbsOp<'a>>, (IsOp<complex::CosOp<'a>>, (IsOp<complex::ExpOp<'a>>, (IsOp<complex::LogOp<'a>>, (IsOp<complex::SinOp<'a>>, (IsOp<complex::SqrtOp<'a>>, (IsOp<complex::TanOp<'a>>, (IsOp<complex::TanhOp<'a>>, (IsOp<complex::PowOp<'a>>, (IsOp<complex::PowiOp<'a>>, ()))))))))))>(ssa, op, &patterns)
    }
}
