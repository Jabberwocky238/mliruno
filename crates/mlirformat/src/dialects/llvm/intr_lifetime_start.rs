use super::*;

#[mlir::op(
    "llvm.intr.lifetime.start",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct LifetimeStartOp {
    pub ptr: ValueId,
}
