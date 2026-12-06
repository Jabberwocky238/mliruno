use super::*;

#[mlir::op(
    "llvm.intr.stackrestore",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct StackRestoreOp {
    pub ptr: ValueId,
}
