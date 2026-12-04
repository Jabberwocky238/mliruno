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
