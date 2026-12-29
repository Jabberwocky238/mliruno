use super::*;

/// `xend`（无操作数）
#[mlir::op(
    "x86.xend",
    asmfmt = "xend",
    mcfmt = "0F 01 D5"
)]
#[derive(PartialEq)]
pub struct Xend {}
