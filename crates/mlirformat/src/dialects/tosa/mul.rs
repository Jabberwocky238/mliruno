#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.mul`: Multiplication operator.
///
/// Elementwise multiplication (Hadamard product) of input1 and input2.
/// Axis of size 1 will be broadcast, as necessary. Rank of input tensors must
/// match.
///
/// This operation is not pure. Undefined behaviour may occur if the specifed
/// shift is out of range or the result overflows.
#[mlir::op("tosa.mul", format = "$input1 `,` $input2 `,` $shift attr-dict `:` functional-type($input1 $input2 $shift, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor, K::Any], results = [K::Tensor]))]
pub struct MulOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub shift_ty: Type<'a>,
    pub output: Type<'a>,
}
