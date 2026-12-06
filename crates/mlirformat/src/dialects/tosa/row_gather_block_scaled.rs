use super::*;

#[mlir::op(
    "tosa.row_gather_block_scaled",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct RowGatherBlockScaledOp {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(row_count_ty)]
    pub row_count: ValueId,
    pub block_size: Attribute<'static>,
    pub values_ty: Vec<Type<'static>>,
    pub indices_ty: Type<'static>,
    pub row_count_ty: Type<'static>,
    pub output: Vec<Type<'static>>,
}
