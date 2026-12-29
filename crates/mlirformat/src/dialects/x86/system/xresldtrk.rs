use super::*;

/// `xresldtrk`（无操作数）
#[mlir::op(
    "x86.xresldtrk",
    asmfmt = "xresldtrk",
    mcfmt = "F2 0F 01 E9"
)]
#[derive(PartialEq)]
pub struct Xresldtrk {}
