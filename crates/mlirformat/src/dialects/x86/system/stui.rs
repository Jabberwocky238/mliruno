use super::*;

/// `stui`（无操作数）
#[mlir::op(
    "x86.stui",
    asmfmt = "stui",
    mcfmt = "F3 0F 01 EF"
)]
#[derive(PartialEq)]
pub struct Stui {}
