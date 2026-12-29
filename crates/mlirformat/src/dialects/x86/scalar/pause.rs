use super::*;

/// `pause`（无操作数）
#[mlir::op(
    "x86.pause",
    asmfmt = "pause",
    mcfmt = "F3 90"
)]
#[derive(PartialEq)]
pub struct Pause {}
