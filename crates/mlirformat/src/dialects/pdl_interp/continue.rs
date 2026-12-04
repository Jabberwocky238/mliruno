#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.continue`: Breaks the current iteration
///
/// `pdl_interp.continue` operation breaks the current iteration within the
/// `pdl_interp.foreach` region and continues with the next iteration from
/// the beginning of the region.
///
/// Example:
///
/// ```mlir
/// pdl_interp.continue
/// ```
#[mlir::op("pdl_interp.continue", format = "attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [ForEachOp], IsTerminator), effects())]
pub struct ContinueOp<'a> {
}
