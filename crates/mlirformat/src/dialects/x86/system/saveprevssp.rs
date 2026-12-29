use super::*;

/// `saveprevssp`（无操作数）
#[mlir::op(
    "x86.saveprevssp",
    asmfmt = "saveprevssp",
    mcfmt = "F3 0F 01 EA"
)]
#[derive(PartialEq)]
pub struct Saveprevssp {}
