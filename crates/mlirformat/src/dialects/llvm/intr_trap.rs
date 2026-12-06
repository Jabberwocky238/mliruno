use super::*;

#[mlir::op(
    "llvm.intr.trap",
    format = "attr-dict"
)]
pub struct Trap {
}
