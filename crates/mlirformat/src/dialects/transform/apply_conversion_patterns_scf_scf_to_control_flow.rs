#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Collects patterns that lower structured control flow ops to unstructured
/// control flow.
#[mlir::op("transform.apply_conversion_patterns.scf.scf_to_control_flow", format = "attr-dict")]
pub struct ApplySCFToControlFlowPatternsOp<'a> {
}
