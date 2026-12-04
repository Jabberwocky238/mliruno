#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.num_elements`: Returns the number of elements for a given shape
///
/// Returns the number of elements for a given shape which is the product of
/// its extents. If the argument is of type `shape` then the result will be of
/// type `size` and potential errors will be propagated. Otherwise, if the
/// argument is and extent tensor `tensor<?xindex>` then the result will be of
/// type `index`.
#[mlir::op("shape.num_elements", format = "$shape attr-dict `:` type($shape) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct NumElementsOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub shape_ty: Type<'a>,
    pub result: Type<'a>,
}
