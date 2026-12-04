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
