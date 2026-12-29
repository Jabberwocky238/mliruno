use super::*;

#[mlir::op(
    "llvm.fptrunc",
    format = "$arg (`fastmath` `` $fastmathFlags^)? attr-dict `:` type($arg) `to` type($res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(arg), LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(res))
)]
pub struct FPTruncOp {
    pub arg: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
