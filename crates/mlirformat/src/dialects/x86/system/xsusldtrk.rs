use super::*;

/// `xsusldtrk`（无操作数）
#[mlir::op(
    "x86.xsusldtrk",
    asmfmt = "xsusldtrk",
    mcfmt = "F2 0F 01 E8"
)]
#[derive(PartialEq)]
pub struct Xsusldtrk {}
