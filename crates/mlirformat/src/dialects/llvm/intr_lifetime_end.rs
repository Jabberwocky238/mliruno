use super::*;

#[mlir::op(
    "llvm.intr.lifetime.end",
    format = "$ptr attr-dict `:` qualified(type($ptr))"
)]
pub struct LifetimeEndOp {
    pub ptr: ValueId,
}
