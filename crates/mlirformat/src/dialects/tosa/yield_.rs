use super::*;

#[mlir::op(
    "tosa.yield",
    format = "$inputs attr-dict `:` type($inputs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(inputs))
)]
pub struct YieldOp {
    pub inputs: Vec<ValueId>,
}
