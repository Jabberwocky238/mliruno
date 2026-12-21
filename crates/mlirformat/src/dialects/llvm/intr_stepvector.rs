use super::*;

#[mlir::op(
    "llvm.intr.stepvector",
    format = "attr-dict `:` type($res)",
    traits(Pure, LLVM_VectorOf<AnySignlessInteger>(res))
)]
pub struct StepVectorOp {
    pub res: Ty,
}
