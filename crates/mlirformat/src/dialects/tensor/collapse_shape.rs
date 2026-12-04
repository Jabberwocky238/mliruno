#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.collapse_shape`: operation to produce a tensor with a smaller rank
///
/// The `tensor.collapse_shape` op produces a new tensor of lower (or equal)
/// rank whose dimension sizes are a reassociation of the original `src` dimensions.
///
/// A reassociation is defined as a continuous grouping of dimensions and is
/// represented by an array of DenseI64ArrayAttr attribute. The reassociation
/// maps are applied to the operand shape to obtain the result shape.
///
///
/// Example:
///
/// ```mlir
/// // Dimension collapse (i, j) -> i' and k -> k'
/// %b = tensor.collapse_shape %a [[0, 1], [2]]
///     : tensor<?x?x?xf32> into tensor<?x?xf32>
/// ```
#[mlir::op("tensor.collapse_shape", asm_name = "collapsed", format = "$src $reassociation attr-dict `:` type($src) `into` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct CollapseShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    pub reassociation: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub result: Type<'a>,
}
