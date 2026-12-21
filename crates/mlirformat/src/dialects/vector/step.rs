use super::*;

#[mlir::op(
    "vector.step",
    format = "attr-dict `:` type($result)",
    traits(Pure, VectorOfRankAndType<1, VectorStepElementType>(result))
)]
pub struct StepOp {
    pub result: Ty,
}
