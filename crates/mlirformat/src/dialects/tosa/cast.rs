use super::*;

#[mlir::op(
    "tosa.cast",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input, output))
)]
pub struct CastOp {
    pub input: ValueId,
    pub output: Type<'static>,
}
