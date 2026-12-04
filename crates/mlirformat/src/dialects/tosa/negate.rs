#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.negate`: Elementwise negate operator.
///
/// Elementwise negation operation.
///
/// This operation is not pure. Undefined behaviour may occur if the calculated
/// result underflows or overflows.
#[mlir::op("tosa.negate", format = "$input1 `,` $input1_zp `,` $output_zp attr-dict `:` functional-type($input1 $input1_zp $output_zp, $output)", results(output), traits(TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct NegateOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input1_zp_ty)]
    pub input1_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub input1_ty: Type<'a>,
    pub input1_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
