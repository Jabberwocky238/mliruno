#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.from_extents`: Creates a shape from extents
///
/// Creates a shape from multiple SSA values representing the extents of
/// the shape.
///
/// ```mlir
/// // Rank 2 shape.
/// %s0 = shape.from_extents %a, %b
/// // Rank 0 shape.
/// %s1 = shape.from_extents
/// ```
#[mlir::op("shape.from_extents", format = "$extents attr-dict `:` type($extents)", results(shape), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct FromExtentsOp<'a> {
    #[slot(extents_ty)]
    pub extents: Vec<ValueId>,
    pub extents_ty: Vec<Type<'a>>,
    #[dtype(is = "!shape.shape")]
    pub shape: Type<'a>,
}
