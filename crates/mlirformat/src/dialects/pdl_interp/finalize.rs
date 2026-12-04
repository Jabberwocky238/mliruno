#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.finalize`: Finalize a pattern match or rewrite sequence
///
/// `pdl_interp.finalize` is used to denote the termination of a match or
/// rewrite sequence.
///
/// Example:
///
/// ```mlir
/// pdl_interp.finalize
/// ```
#[mlir::op("pdl_interp.finalize", format = "attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct FinalizeOp<'a> {
}
