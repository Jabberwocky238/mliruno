use super::*;

#[mlir::op(
    "llvm.trunc",
    format = "$arg (`overflow` `` $overflowFlags^)? attr-dict `:` type($arg) `to` type($res)",
    traits(Pure, LLVM_ScalarOrVectorOf<AnySignlessInteger>(arg), LLVM_ScalarOrVectorOf<AnySignlessInteger>(res))
)]
pub struct TruncOp {
    pub arg: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none", int = "i32")]
    pub overflow_flags: IntegerOverflowFlags,
    pub res: Ty,
}
