use super::*;

#[mlir::op(
    "tosa.row_gather",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct RowGatherOp {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(row_count_ty)]
    pub row_count: ValueId,
    pub values_ty: Type<'static>,
    pub indices_ty: Type<'static>,
    pub row_count_ty: Type<'static>,
    pub output: Type<'static>,
}
