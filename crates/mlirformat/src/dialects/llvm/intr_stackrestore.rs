use super::*;

#[mlir::op(
    "llvm.intr.stackrestore",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    traits(LLVM_AnyPointer(ptr))
)]
pub struct StackRestoreOp {
    pub ptr: ValueId,
}
