use super::*;

#[mlir::op(
    "tosa.gather",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct GatherOp {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    pub values_ty: Type<'static>,
    pub indices_ty: Type<'static>,
    pub output: Type<'static>,
}
