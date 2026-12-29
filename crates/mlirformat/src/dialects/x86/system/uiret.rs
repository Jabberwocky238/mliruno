use super::*;

/// `uiret`（无操作数）
#[mlir::op(
    "x86.uiret",
    asmfmt = "uiret",
    mcfmt = "F3 0F 01 EC"
)]
#[derive(PartialEq)]
pub struct Uiret {}
