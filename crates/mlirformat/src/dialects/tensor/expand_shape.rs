#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.expand_shape`: operation to produce a tensor with a higher rank
///
/// The `tensor.expand_shape` op produces a tensor of higher (or equal)
/// rank than the operand `src` whose dimension sizes are a reassociation of
/// `src`.
///
/// A reassociation is defined as a continuous grouping of dimensions and is
/// represented with an array of DenseI64ArrayAttr attribute. The reassociation
/// maps applied to the result tensor with the higher rank must result in the
/// operand tensor with the smaller rank.
///
/// The representation for the output shape supports a partially-static
/// specification via attributes specified through the `static_output_shape`
/// argument. A special sentinel value `ShapedType::kDynamic` encodes that the
/// corresponding entry has a dynamic value. Both the number of SSA inputs in
/// `output_shape` and the number of `ShapedType::kDynamic` entries in
/// `static_output_shape` match the number of dynamic dimensions in the result
/// type.
///
/// Example:
///
/// ```mlir
/// // Dimension expansion i -> (i', j') and (k) -> (k')
/// %b = tensor.expand_shape %a [[0, 1], [2]] output_shape [%sz0, %sz1, 32]
///     : tensor<?x32xf32> into tensor<?x?x32xf32>
/// ```
#[mlir::op("tensor.expand_shape", asm_name = "expanded", format = "$src $reassociation `output_shape` custom<DynamicIndexList>($output_shape, $static_output_shape) attr-dict `:` type($src) `into` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("static_output_shape" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(results = [K::Tensor]))]
pub struct ExpandShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(output_shape_ty)]
    pub output_shape: Vec<ValueId>,
    pub reassociation: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_output_shape: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub output_shape_ty: Type<'a>,
    pub result: Type<'a>,
}
