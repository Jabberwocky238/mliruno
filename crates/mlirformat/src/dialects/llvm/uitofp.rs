use super::*;

#[mlir::op(
    "llvm.uitofp",
    format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)",
    traits(Pure, LLVM_ScalarOrVectorOf<AnySignlessInteger>(arg), LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(res))
)]
pub struct UIToFPOp {
    pub arg: ValueId,
    #[name = "nonNeg"]
    pub non_neg: bool,
    pub res: Ty,
}
