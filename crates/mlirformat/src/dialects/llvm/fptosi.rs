use super::*;

#[mlir::op(
    "llvm.fptosi",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res))
)]
pub struct FPToSIOp {
    pub arg: ValueId,
    pub res: Ty,
}
