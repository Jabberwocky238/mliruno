#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.add`: Elementwise addition operator.
///
/// Elementwise addition of input1 and input2. Axis of size 1 will be broadcast,
/// as necessary. Rank of input tensors must match.
///
/// This operation is not pure. Undefined behaviour may occur if the calculated
/// result overflows.
///
/// Example:
///
/// ```mlir
/// // Elementwise addition.
/// %out = tosa.add %input1, %input2 : tensor<12x6xf32>, tensor<12x6xf32> -> tensor<12x6xf32>
///
/// // Elementwise addition with broadcasting.
/// %out = tosa.add %input1, %input2 : tensor<12x6xsi32>, tensor<1x1xsi32> -> tensor<12x6xsi32>
/// ```
#[mlir::op("tosa.add", format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)", results(output), traits(IsCommutative, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct AddOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
