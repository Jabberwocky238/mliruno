use super::*;

#[mlir::op(
    "llvm.mlir.poison",
    format = "attr-dict `:` type($res)",
    traits(Pure, ConstantLike, LLVM_Type(res))
)]
pub struct PoisonOp {
    pub res: Ty,
}
