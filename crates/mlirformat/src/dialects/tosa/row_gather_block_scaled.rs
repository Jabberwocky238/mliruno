#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.row_gather_block_scaled`: Row gather operation for block-scaled and non-block-scaled data.
///
/// Generate a tensor-list which contains a data tensor and an optional scale
/// tensor based on the input indices and row_count. The number of consecutive
/// rows gathered for each index is specified in row_count.
///
/// The variadic `values` operands and results model the flattened
/// `tensor_list_t` form from the TOSA spec:
/// - non-block-scaled: 1 input value tensor and 1 result tensor
/// - block-scaled: data + scale input tensors and data + scale result tensors
///
/// This operation follows the TOSA 1.1 draft specification and may evolve as
/// the specification is updated.
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// indices are out of range.
///
/// Generic form only (directive `operands`).
#[mlir::op("tosa.row_gather_block_scaled", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), ods("block_size" = C::DialectCases("tosa.block_size", Pick::OneOf(&["BLOCK_SIZE_1", "BLOCK_SIZE_32"]))))]
pub struct RowGatherBlockScaledOp<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(row_count_ty)]
    pub row_count: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub values_ty: Vec<Type<'a>>,
    pub indices_ty: Type<'a>,
    pub row_count_ty: Type<'a>,
    pub output: Vec<Type<'a>>,
}
