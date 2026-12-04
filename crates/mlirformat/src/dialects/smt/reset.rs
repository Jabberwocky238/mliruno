#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.reset`: reset the solver
#[mlir::op("smt.reset", format = "attr-dict")]
pub struct ResetOp<'a> {
}
