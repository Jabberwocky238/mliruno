use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.fptrunc",
    format = "$arg (`fastmath` `` $fastmathFlags^)? attr-dict `:` type($arg) `to` type($res)",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(arg), LLVM_ScalarOrVectorOf<LLVM_AnyFloat>(res))
)]
pub struct FPTruncOp {
    pub arg: ValueId,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
