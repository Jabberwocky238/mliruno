use super::*;

#[mlir::op(
    "llvm.mlir.zero",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, LLVM_Type(res), Zero(res))
)]
pub struct ZeroOp {
    pub res: Type<'static>,
}
