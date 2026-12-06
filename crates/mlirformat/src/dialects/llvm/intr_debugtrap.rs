use super::*;

#[mlir::op(
    "llvm.intr.debugtrap",
    format = "attr-dict"
)]
pub struct DebugTrap {
}
