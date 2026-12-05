//! `convert-complex-to-libm` (upstream `ComplexToLibm.cpp`): complex ops of `complex<f32>` /
//! `complex<f64>` (and those giving their element, `complex.abs` and `complex.angle`) calls of
//! libm's complex functions

use core::marker::PhantomData;

use mlircontext::{Contains, OpId, Type, SSA};
use mlirformat::{complex, func};
use moremath::Executor;

use super::_libm;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// A complex op libm has a function of: its f32 and f64 names (`"csinf,csin"`)
pub trait ComplexLibmFn {
    const NAMES: &'static str;
    const PATTERN: &'static str;
}

impl ComplexLibmFn for complex::PowOp<'_> {
    const NAMES: &'static str = "cpowf,cpow";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.pow>";
}

impl ComplexLibmFn for complex::SqrtOp<'_> {
    const NAMES: &'static str = "csqrtf,csqrt";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.sqrt>";
}

impl ComplexLibmFn for complex::TanhOp<'_> {
    const NAMES: &'static str = "ctanhf,ctanh";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.tanh>";
}

impl ComplexLibmFn for complex::CosOp<'_> {
    const NAMES: &'static str = "ccosf,ccos";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.cos>";
}

impl ComplexLibmFn for complex::SinOp<'_> {
    const NAMES: &'static str = "csinf,csin";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.sin>";
}

impl ComplexLibmFn for complex::ConjOp<'_> {
    const NAMES: &'static str = "conjf,conj";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.conj>";
}

impl ComplexLibmFn for complex::LogOp<'_> {
    const NAMES: &'static str = "clogf,clog";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.log>";
}

impl ComplexLibmFn for complex::AbsOp<'_> {
    const NAMES: &'static str = "cabsf,cabs";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.abs>";
}

impl ComplexLibmFn for complex::AngleOp<'_> {
    const NAMES: &'static str = "cargf,carg";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.angle>";
}

impl ComplexLibmFn for complex::TanOp<'_> {
    const NAMES: &'static str = "ctanf,ctan";
    const PATTERN: &'static str = "ScalarOpToLibmCall<complex.tan>";
}

/// `ScalarOpToLibmCall`: the op a call of libm, of the float its result is or is made of
pub struct ComplexOpToLibmCall<T>(PhantomData<T>);

impl<'a, O: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<T>, T: ComplexLibmFn> Pattern<'a, O> for ComplexOpToLibmCall<T> {
    const NAME: &'static str = T::PATTERN;

    fn matches(op: &O) -> bool {
        Contains::<T>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(&r) = b.results(op).first() else { return false };
        let double = match b.value_type(r) {
            Type::Complex(e) => _libm::double(e),
            t => _libm::double(t),
        };
        _libm::call(rw, op, T::NAMES, double, false)
    }
}

/// `convert-complex-to-libm`, on a `builtin.module`: the ops it has patterns of are illegal
pub struct ConvertComplexToLibm;

impl<'a, O: mlirformat::Registry<'a> + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<complex::PowOp<'a>> + Contains<complex::SqrtOp<'a>> + Contains<complex::TanhOp<'a>> + Contains<complex::CosOp<'a>> + Contains<complex::SinOp<'a>> + Contains<complex::ConjOp<'a>> + Contains<complex::LogOp<'a>> + Contains<complex::AbsOp<'a>> + Contains<complex::AngleOp<'a>> + Contains<complex::TanOp<'a>>, X: Executor + Sync> Pass<'a, O, X> for ConvertComplexToLibm {
    const NAME: &'static str = "convert-complex-to-libm";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, (ComplexOpToLibmCall<complex::PowOp<'a>>, (ComplexOpToLibmCall<complex::SqrtOp<'a>>, (ComplexOpToLibmCall<complex::TanhOp<'a>>, (ComplexOpToLibmCall<complex::CosOp<'a>>, (ComplexOpToLibmCall<complex::SinOp<'a>>, (ComplexOpToLibmCall<complex::ConjOp<'a>>, (ComplexOpToLibmCall<complex::LogOp<'a>>, (ComplexOpToLibmCall<complex::AbsOp<'a>>, (ComplexOpToLibmCall<complex::AngleOp<'a>>, (ComplexOpToLibmCall<complex::TanOp<'a>>, ()))))))))))> = Selection::all();
        apply_partial_conversion::<O, _, (), (IsOp<complex::PowOp<'a>>, (IsOp<complex::SqrtOp<'a>>, (IsOp<complex::TanhOp<'a>>, (IsOp<complex::CosOp<'a>>, (IsOp<complex::SinOp<'a>>, (IsOp<complex::ConjOp<'a>>, (IsOp<complex::LogOp<'a>>, (IsOp<complex::AbsOp<'a>>, (IsOp<complex::AngleOp<'a>>, (IsOp<complex::TanOp<'a>>, ()))))))))))>(ssa, op, &patterns)
    }
}
