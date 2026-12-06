use super::*;

#[mlir::op(
    "tosa.const",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ConstOp {
    pub values: Attribute<'static>,
    pub output: Type<'static>,
}
