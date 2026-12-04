#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.from_extent_tensor`: Creates a shape from a tensor of extents
///
/// Creates a shape from a 1D integral tensor of extents. The rank of the
/// resulting shape equals the number of elements in the tensor, and the
/// extents match the values of the elements.
#[mlir::op("shape.from_extent_tensor", format = "$input attr-dict `:` type($input)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor]))]
pub struct FromExtentTensorOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    #[dtype(is = "!shape.shape")]
    pub result: Type<'a>,
}
