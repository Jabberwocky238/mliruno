#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that tensor ops (such as tensor.generate) should be replaced with
/// constants (arith.constant) when possible.
#[mlir::op("transform.apply_patterns.tensor.rewrite_as_constant", format = "(`aggressive` $aggressive^)? attr-dict")]
pub struct ApplyRewriteTensorOpsAsConstantPatternsOp<'a> {
    pub aggressive: bool,
}
