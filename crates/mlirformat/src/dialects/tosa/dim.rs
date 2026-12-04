#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.dim`: Extract size of dimension from input tensor.
///
/// Returns a length 1 shape_t of the size of the input tensor for the given axis.
#[mlir::op("tosa.dim", format = "$input1 attr-dict `:` functional-type($input1, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator), effects(), ods("axis" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Tensor]))]
pub struct DimOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}
