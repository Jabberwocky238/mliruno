#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.scatter`: Scatter operation.
///
/// The values_out tensor is set to the values_in tensor with data modified as
/// follows: data from the input tensor is inserted at the positions specified
/// by the indices tensor. N is the number of batches, W the number of indices
/// in each batch, K the range of each index and C the number data channels for
/// each index. It is not permitted to repeat the same output index within a
/// single SCATTER operation and so each output index occurs at most once. It
/// follows that K >= W. In use cases that require multiple updates to the same
/// output position, these must be decomposed into multiple SCATTER operations.
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// indices are out of range or duplicate indices are provided.
#[mlir::op("tosa.scatter", format = "$values_in `,` $indices `,` $input attr-dict `:` functional-type($values_in $indices $input, $values_out)", results(values_out), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any, K::Tensor], results = [K::Tensor]))]
pub struct ScatterOp<'a> {
    #[slot(values_in_ty)]
    pub values_in: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(input_ty)]
    pub input: ValueId,
    pub values_in_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub input_ty: Type<'a>,
    pub values_out: Type<'a>,
}
