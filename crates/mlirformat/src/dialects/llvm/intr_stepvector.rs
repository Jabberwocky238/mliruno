use super::*;

#[mlir::op(
    "llvm.intr.stepvector",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct StepVectorOp {
    pub res: Type<'static>,
}
