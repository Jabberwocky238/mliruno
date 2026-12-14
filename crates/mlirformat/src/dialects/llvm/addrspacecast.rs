use super::*;

#[mlir::op(
    "llvm.addrspacecast",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(arg), LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(res))
)]
pub struct AddrSpaceCastOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
