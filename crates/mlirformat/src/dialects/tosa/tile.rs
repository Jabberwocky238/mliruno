use super::*;

#[mlir::op(
    "tosa.tile",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct TileOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(multiples_ty)]
    pub multiples: ValueId,
    pub input1_ty: Type<'static>,
    pub multiples_ty: Type<'static>,
    pub output: Type<'static>,
}
