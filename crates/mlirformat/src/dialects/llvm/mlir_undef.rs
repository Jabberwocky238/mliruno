use super::*;

#[mlir::op(
    "llvm.mlir.undef",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, LLVM_Type(res))
)]
pub struct UndefOp {
    pub res: Type<'static>,
}
