#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.get_extent`: Gets the specified extent from a shape or extent tensor
///
/// Gets the extent indexed by `dim` from the `shape` operand. If the shape is
/// an error then it returns an invalid size.
#[mlir::op("shape.get_extent", format = "$shape `,` $dim attr-dict `:` type($shape) `,` type($dim) `->` type($extent)", results(extent), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GetExtentOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    #[slot(dim_ty)]
    pub dim: ValueId,
    pub shape_ty: Type<'a>,
    pub dim_ty: Type<'a>,
    pub extent: Type<'a>,
}
