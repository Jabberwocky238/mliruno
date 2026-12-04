#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.row_gather`: Row gather operation.
///
/// Generate a tensor based on the input indices and row_count. The number of
/// consecutive rows gathered for each index is specified in row_count. N is
/// the number of batches, W is the number of indices in each batch, K is
/// the range of each index, and C is the number of data channels for each
/// index. The values tensor has shape [N, K, C] and the output tensor has shape
/// [N, W * row_count, C].
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// indices are out of range.
#[mlir::op("tosa.row_gather", format = "$values `,` $indices `,` $row_count attr-dict `:` functional-type($values $indices $row_count, $output)", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct RowGatherOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(row_count_ty)]
    pub row_count: ValueId,
    pub values_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub row_count_ty: Type<'a>,
    pub output: Type<'a>,
}
