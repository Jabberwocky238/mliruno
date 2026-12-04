#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The tosa ops of the custom form of TOSA's C++: operands, the attributes (properties among
// them, an enum by its case alone) and the functional type; `tosa.cond_if` and
// `tosa.while_loop` with their regions


// ---- from tosa.gen.rs ----

/// `tosa.abs`: Elementwise abs operator.
///
/// Elementwise absolute value operation.
///
/// This operation is not pure. Undefined behaviour may occur if the
/// calculated result underflows.
///
/// Example:
///
/// ```mlir
/// %output = tosa.abs(%input1) : (tensor<21x3xf32>) -> tensor<21x3xf32>
/// ```
#[mlir::op("tosa.abs", format = "$input1 attr-dict `:` functional-type($input1, $output)", results(output), traits(ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct AbsOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}
