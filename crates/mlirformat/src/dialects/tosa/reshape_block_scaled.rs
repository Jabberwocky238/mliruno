use super::*;

#[mlir::op(
    "tosa.reshape_block_scaled",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ReshapeBlockScaledOp {
    pub input: Vec<ValueId>,
    pub new_value_shape: ValueId,
    pub block_size: Attribute<'static>,
    pub output: Vec<Type<'static>>,
}
