use super::*;

/// Breakpoint Op
#[mlir::op(
    "nvvm.breakpoint",
    format = "attr-dict"
)]
pub struct BreakpointOp {
}
