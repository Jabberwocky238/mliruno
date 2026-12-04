#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.to_extent_tensor`: Creates a dimension tensor from a shape
///
/// Converts a shape to a 1D integral tensor of extents. The number of elements
/// in the tensor equals the rank of the shape, and the elements equal the
/// extents of the shape.
///
/// If the shape represents an error, this op's behavior is undefined.
#[mlir::op("shape.to_extent_tensor", format = "$input attr-dict `:` type($input) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Tensor]))]
pub struct ToExtentTensorOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
