use super::*;

#[mlir::op(
    "llvm.mlir.zero",
    format = "attr-dict `:` type($res)",
    traits(Pure, ConstantLike, LLVM_Type(res), Zero(res))
)]
pub struct ZeroOp {
    pub res: Ty,
}
