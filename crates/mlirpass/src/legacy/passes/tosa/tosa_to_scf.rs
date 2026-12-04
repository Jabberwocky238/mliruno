use crate::{TosaToScf};
use mlirformat::Error;
use crate::pass;
use crate::{Action, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("tosa-to-scf", on = "func.func", ty = TosaToScfPass)]
pub fn tosa_to_scf<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    TosaToScf::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.legal_dialect("tensor").legal_dialect("scf").illegal_op(crate::op_key!(mlirformat::tosa::IfOp)).illegal_op(crate::op_key!(mlirformat::tosa::ScatterOp)).illegal_op(crate::op_key!(mlirformat::tosa::WhileOp)).unknown(Action::Legal);
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
