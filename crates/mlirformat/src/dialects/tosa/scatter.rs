use super::*;

#[mlir::op(
    "tosa.scatter",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(values_out),
    traits(TosaResolvableShapeOperands)
)]
pub struct ScatterOp {
    #[slot(values_in_ty)]
    pub values_in: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(input_ty)]
    pub input: ValueId,
    pub values_in_ty: Type<'static>,
    pub indices_ty: Type<'static>,
    pub input_ty: Type<'static>,
    pub values_out: Type<'static>,
}
