use super::*;

#[mlir::op(
    "vector.step",
    format = "attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, VectorOfRankAndType<1, VectorStepElementType>(result))
)]
pub struct StepOp {
    pub result: Ty,
}
