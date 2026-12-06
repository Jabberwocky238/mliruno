use super::*;

#[mlir::op(
    "tosa.reduce_product",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct ReduceProductOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub axis: Attribute<'static>,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}
