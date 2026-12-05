use alloc::vec::Vec;

use mlirformat::{complex, Type};
use crate::patterns;

use crate::{ConversionRewriter as Cr, Libm, OpId, ValueId};

pub struct ComplexToLibm;

#[patterns]
#[map(complex::PowOp => "cpowf,cpow", via = Self::complex)]
#[map(complex::SqrtOp => "csqrtf,csqrt", via = Self::complex)]
#[map(complex::TanhOp => "ctanhf,ctanh", via = Self::complex)]
#[map(complex::CosOp => "ccosf,ccos", via = Self::complex)]
#[map(complex::SinOp => "csinf,csin", via = Self::complex)]
#[map(complex::ConjOp => "conjf,conj", via = Self::complex)]
#[map(complex::LogOp => "clogf,clog", via = Self::complex)]
#[map(complex::AbsOp => "cabsf,cabs", via = Self::complex)]
#[map(complex::AngleOp => "cargf,carg", via = Self::complex)]
#[map(complex::TanOp => "ctanf,ctan", via = Self::complex)]
impl ComplexToLibm {
    fn complex(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], to: &str) -> bool {
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let double = match &ty {
            Type::Complex(e) => Libm::float(e),
            t => Libm::float(t),
        };
        Libm::call(cr, op, to, double, false)
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/complex/convert_complex_to_libm.rs, to port onto SSA<O> ----

use crate::{ComplexToLibm};
use mlirformat::Error;
use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("convert-complex-to-libm", on = "builtin.module")]
pub fn convert_complex_to_libm<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    ComplexToLibm::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.legal_dialect("func");
    for r in ComplexToLibm::roots() {
        target.illegal_op(r);
    }
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
