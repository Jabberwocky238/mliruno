use super::*;

#[mlir::op(
    "tosa.log2_floor_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks)
)]
pub struct Log2FloorShapeOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}
