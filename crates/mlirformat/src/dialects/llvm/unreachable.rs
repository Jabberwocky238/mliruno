use super::*;

#[mlir::op(
    "llvm.unreachable",
    format = "attr-dict",
    traits(IsTerminator)
)]
pub struct UnreachableOp {
}
