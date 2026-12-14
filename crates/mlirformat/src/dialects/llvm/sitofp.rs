use super::*;

#[mlir::op(
    "llvm.sitofp",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<AnySignlessInteger>(arg), LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(res))
)]
pub struct SIToFPOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
