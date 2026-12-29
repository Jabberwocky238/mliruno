use super::*;

/// `clui`（无操作数）
#[mlir::op(
    "x86.clui",
    asmfmt = "clui",
    mcfmt = "F3 0F 01 EE"
)]
#[derive(PartialEq)]
pub struct Clui {}
