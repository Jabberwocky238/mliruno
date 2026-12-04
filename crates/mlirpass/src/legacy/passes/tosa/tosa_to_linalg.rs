use crate::{TosaToLinalg, TosaToTensor};
use mlirformat::Error;
use crate::pass;
use crate::{Action, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("tosa-to-linalg", on = "func.func", ty = TosaToLinalgPass)]
pub fn tosa_to_linalg<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let tc = TosaToTensor::converter();
    let mut patterns = ConversionPatterns::default();
    let i = patterns.converter(&tc);
    TosaToLinalg::populate(&mut patterns, i);
    let mut target = ConversionTarget::default();
    target.legal_dialect("linalg").legal_dialect("tensor").legal_dialect("scf").illegal_dialect("tosa");
    for o in [crate::op_key!(mlirformat::tosa::ApplyScaleOp), crate::op_key!(mlirformat::tosa::ConstOp), crate::op_key!(mlirformat::tosa::ConstShapeOp), crate::op_key!(mlirformat::tosa::ConcatOp), crate::op_key!(mlirformat::tosa::SliceOp), crate::op_key!(mlirformat::tosa::ReshapeOp), crate::op_key!(mlirformat::tosa::PadOp)] {
        target.legal_op(o);
    }
    target.unknown(Action::Legal);
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Full)
}
