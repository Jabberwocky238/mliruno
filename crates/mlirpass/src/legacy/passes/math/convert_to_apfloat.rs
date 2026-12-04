use mlirformat::Error;

use crate::{ApFloatLowering, Body, OpId, PatternSet, Run};

/// Applies `patterns` to each op under `op`, failing where they report an error
fn lower(body: &mut Body<'_>, op: OpId, patterns: &PatternSet) -> Result<(), Error> {
    let before = body.diagnostics().len();
    body.walk_and_apply(op, patterns);
    let failed = body.diagnostics()[before..].iter().any(|d| d.severity == crate::Severity::Error);
    if failed { Err("APFloat lowering failed".into()) } else { Ok(()) }
}

#[crate::pass("convert-arith-to-apfloat")]
pub struct ConvertArithToApFloat {}

impl Run for ConvertArithToApFloat {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut patterns = PatternSet::default();
        ApFloatLowering::arith(&mut patterns, op);
        lower(body, op, &patterns)
    }
}

#[crate::pass("convert-math-to-apfloat")]
pub struct ConvertMathToApFloat {}

impl Run for ConvertMathToApFloat {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut patterns = PatternSet::default();
        ApFloatLowering::math(&mut patterns, op);
        lower(body, op, &patterns)
    }
}
