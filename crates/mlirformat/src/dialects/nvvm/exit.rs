use super::*;

/// Exit Op
#[mlir::op(
    "nvvm.exit",
    format = "attr-dict"
)]
pub struct ExitOp {
}
