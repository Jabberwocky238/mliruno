use super::*;

/// `stgi`（无操作数）
#[mlir::op(
    "x86.stgi",
    asmfmt = "stgi",
    mcfmt = "0F 01 DC"
)]
#[derive(PartialEq)]
pub struct Stgi {}
