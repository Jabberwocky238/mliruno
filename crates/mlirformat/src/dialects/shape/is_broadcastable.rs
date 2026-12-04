#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.is_broadcastable`: Determines if 2+ shapes can be successfully broadcasted
///
/// Given multiple input shapes or extent tensors, return a predicate
/// specifying if they are broadcastable. This broadcastable follows the same
/// logic as what shape.broadcast documents.
///
/// Concretely, shape.is_broadcastable returning true implies that
/// shape.broadcast will not give an error, and shape.cstr_broadcastable will
/// not result in an assertion failure. Similarly, false implies an error or
/// assertion failure.
///
/// Example:
/// ```mlir
/// %true = shape.is_broadcastable [2,2], [3,1,2]
/// %false = shape.is_broadcastable [2,2], [3,2]
/// ```
#[mlir::op("shape.is_broadcastable", format = "$shapes attr-dict `:` type($shapes)", results(result), traits(IsCommutative), kinds(results = [K::Integer]))]
pub struct IsBroadcastableOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub shapes_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
