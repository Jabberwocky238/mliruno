#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.reduce_product`: Reduce Product operator.
///
/// Reduce a tensor along the given axis by computing the product of the axis.
///
/// This operation is not pure. Undefined behaviour may occur if the accumulated
/// result overflows.
#[mlir::op("tosa.reduce_product", format = "$input attr-dict `:` functional-type($input, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), ods("axis" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct ReduceProductOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
