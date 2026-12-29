use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.row_gather_block_scaled",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, AnyTypeOf<Tosa_Tensor3D>(values, output), AnyTypeOf<Tosa_IndexTensor2D>(indices), AnyTypeOf<Tosa_ScalarInt32Tensor>(row_count))
)]
pub struct RowGatherBlockScaledOp {
    pub values: Vec<ValueId>,
    pub indices: ValueId,
    pub row_count: ValueId,
    pub block_size: Attr,
    pub output: Vec<Ty>,
}
