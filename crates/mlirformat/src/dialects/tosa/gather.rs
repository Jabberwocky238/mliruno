#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.gather`: Gather operation.
///
/// Generate a tensor for which each element in the output is a subtensor of the
/// values tensor based on the indices. N is the number of batches, W the number
/// of indices in each batch, K the range of each index and C the number data
/// channels for each index.
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// indices are out of range.
#[mlir::op("tosa.gather", format = "$values `,` $indices attr-dict `:` functional-type($values $indices, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any], results = [K::Tensor]))]
pub struct GatherOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    pub values_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub output: Type<'a>,
}
