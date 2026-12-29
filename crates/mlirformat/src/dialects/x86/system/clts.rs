use super::*;

/// `clts`（无操作数）
#[mlir::op(
    "x86.clts",
    asmfmt = "clts",
    mcfmt = "0F 06"
)]
#[derive(PartialEq)]
pub struct Clts {}
