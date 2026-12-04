#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.reshape`: tensor reshape operation
///
/// The `reshape` operation converts a tensor from one type to an equivalent
/// type with a provided shape. The source and destination types are compatible
/// if both have the same element type, same number of elements. The following
/// combinations are possible:
///
/// a. Source type is ranked or unranked. Shape argument has static size.
/// Result type is ranked.
///
/// ```mlir
/// // Reshape statically-shaped tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<4x1xf32>, tensor<1xi32>) -> tensor<4xf32>
/// %dst0 = tensor.reshape %src(%shape0)
///          : (tensor<4x1xf32>, tensor<2xi32>) -> tensor<2x2xf32>
/// // Flatten unranked tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<*xf32>, tensor<1xi32>) -> tensor<?xf32>
/// ```
///
/// b. Source type is ranked or unranked. Shape argument has dynamic size.
/// Result type is unranked.
///
/// ```mlir
/// // Reshape dynamically-shaped 1D tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<?xf32>, tensor<?xi32>) -> tensor<*xf32>
/// // Reshape unranked tensor.
/// %dst = tensor.reshape %src(%shape)
///          : (tensor<*xf32>, tensor<?xi32>) -> tensor<*xf32>
/// ```
#[mlir::op("tensor.reshape", asm_name = "reshape", format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct ReshapeOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub source_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    pub result: Type<'a>,
}
