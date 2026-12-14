use super::*;

#[mlir::op(
    "tosa.row_gather",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor3D>(values, output), AnyTypeOf<Tosa_IndexTensor2D>(indices), AnyTypeOf<Tosa_ScalarInt32Tensor>(row_count))
)]
pub struct RowGatherOp {
    pub values: ValueId,
    pub indices: ValueId,
    pub row_count: ValueId,
    pub output: Type<'static>,
}
