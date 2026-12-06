use super::*;

#[mlir::op(
    "tosa.reshape_block_scaled",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ReshapeBlockScaledOp {
    #[slot(input_ty)]
    pub input: Vec<ValueId>,
    #[slot(new_value_shape_ty)]
    pub new_value_shape: ValueId,
    pub block_size: Attribute<'static>,
    pub input_ty: Vec<Type<'static>>,
    pub new_value_shape_ty: Type<'static>,
    pub output: Vec<Type<'static>>,
}
