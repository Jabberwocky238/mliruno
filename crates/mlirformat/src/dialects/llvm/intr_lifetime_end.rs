use super::*;

#[mlir::op(
    "llvm.intr.lifetime.end",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    traits(LLVM_AnyPointer(ptr))
)]
pub struct LifetimeEndOp {
    pub ptr: ValueId,
}
