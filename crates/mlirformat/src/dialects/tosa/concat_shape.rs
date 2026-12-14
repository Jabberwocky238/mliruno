use super::*;

#[mlir::op(
    "tosa.concat_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator, AnyTypeOf<Tosa_Shape>(input, output), ConcatShapeRanks(input, output))
)]
pub struct ConcatShapeOp {
    pub input: Vec<ValueId>,
    pub output: Type<'static>,
}
