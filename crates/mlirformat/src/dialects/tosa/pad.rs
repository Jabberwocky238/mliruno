use super::*;

#[mlir::op(
    "tosa.pad",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct PadOp {
    pub input1: ValueId,
    pub padding: ValueId,
    pub pad_const: ValueId,
    pub output: Type<'static>,
}
