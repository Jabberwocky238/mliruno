use super::*;

#[mlir::op(
    "llvm.ptrtoaddr",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res), PtrToAddr(res))
)]
pub struct PtrToAddrOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
