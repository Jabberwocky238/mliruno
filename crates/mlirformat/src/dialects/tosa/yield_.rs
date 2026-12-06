use super::*;

#[mlir::op(
    "tosa.yield",
    format = "$inputs attr-dict `:` type($inputs)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct YieldOp {
    pub inputs: Vec<ValueId>,
}
