#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.cstr_broadcastable`: Determines if 2+ shapes can be successfully broadcasted
///
/// Given input shapes or extent tensors, return a witness specifying if they
/// are broadcastable. This broadcastable follows the same logic as what
/// shape.broadcast documents.
///
/// "cstr" operations represent runtime assertions.
///
/// Example:
/// ```mlir
/// %w0 = shape.cstr_broadcastable [2,2], [3,1,2] // Passing
/// %w1 = shape.cstr_broadcastable [2,2], [3,2] // Failure
/// ```
#[mlir::op("shape.cstr_broadcastable", format = "$shapes attr-dict `:` type($shapes)", results(result), traits(IsCommutative))]
pub struct CstrBroadcastableOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub shapes_ty: Vec<Type<'a>>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}
