use super::*;

#[mlir::op(
    "llvm.intr.lifetime.start",
    format = "$ptr attr-dict `:` qualified(type($ptr))",
    traits(LLVM_AnyPointer(ptr))
)]
pub struct LifetimeStartOp {
    pub ptr: ValueId,
}
