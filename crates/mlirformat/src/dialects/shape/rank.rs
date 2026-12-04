#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.rank`: Gets the rank of a shape
///
/// Returns the rank of the shape or extent tensor, i.e. the number of extents.
#[mlir::op("shape.rank", format = "$shape attr-dict `:` type($shape) `->` type($rank)", results(rank), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct RankOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub shape_ty: Type<'a>,
    pub rank: Type<'a>,
}
