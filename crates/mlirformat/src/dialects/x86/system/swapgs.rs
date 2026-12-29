use super::*;

/// `swapgs`（无操作数）
#[mlir::op(
    "x86.swapgs",
    asmfmt = "swapgs",
    mcfmt = "0F 01 F8"
)]
#[derive(PartialEq)]
pub struct Swapgs {}
