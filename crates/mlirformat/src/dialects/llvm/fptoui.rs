use super::*;

#[mlir::op(
    "llvm.fptoui",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res))
)]
pub struct FPToUIOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
