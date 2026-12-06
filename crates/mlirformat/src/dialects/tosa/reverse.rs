use super::*;

#[mlir::op(
    "tosa.reverse",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaResolvableShapeOperands)
)]
pub struct ReverseOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub axis: Attribute<'static>,
    pub input1_ty: Type<'static>,
    pub output: Type<'static>,
}
