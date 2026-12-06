use super::*;

#[mlir::op(
    "tosa.concat_shape",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, TosaShapeOperator)
)]
pub struct ConcatShapeOp {
    #[slot(input_ty)]
    pub input: Vec<ValueId>,
    pub input_ty: Vec<Type<'static>>,
    pub output: Type<'static>,
}
