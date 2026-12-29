use super::*;

#[mlir::op(
    "llvm.ptrtoaddr",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res)),
    verify(PtrToAddr(res))
)]
pub struct PtrToAddrOp {
    pub arg: ValueId,
    pub res: Ty,
}
