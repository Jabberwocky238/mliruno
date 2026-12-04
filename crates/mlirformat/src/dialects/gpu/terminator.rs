#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.terminator`: Terminator for GPU launch regions.
///
/// A terminator operation for regions that appear in the body of `gpu.launch`
/// operation.  These regions are not expected to return any value so the
/// terminator takes no operands.
#[mlir::op("gpu.terminator", format = "attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::gpu::LaunchOp], IsTerminator), effects())]
pub struct TerminatorOp<'a> {
}
