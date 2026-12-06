use super::*;

#[mlir::op(
    "llvm.intr.stepvector",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct StepVectorOp {
    pub res: Type<'static>,
}
