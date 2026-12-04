use mlirformat::Error;

use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId, TosaToMlProgram};

/// TosaToMLProgram (TosaToMLProgramPass.cpp): TOSA's variables `ml_program` globals, a partial
/// conversion
#[pass("tosa-to-mlprogram", on = "builtin.module", ty = TosaToMlProgramPass)]
pub fn tosa_to_ml_program<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    TosaToMlProgram::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.illegal_op(crate::op_key!(mlirformat::tosa::VariableOp)).illegal_op(crate::op_key!(mlirformat::tosa::VariableReadOp)).illegal_op(crate::op_key!(mlirformat::tosa::VariableWriteOp)).legal_dialect("ml_program");
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
