use super::*;

#[mlir::op(
    "llvm.intr.stepvector",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_VectorOf<AnySignlessInteger>(res))
)]
pub struct StepVectorOp {
    pub res: Type<'static>,
}
