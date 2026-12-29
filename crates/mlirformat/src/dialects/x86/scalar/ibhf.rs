use super::*;

/// `ibhf`（无操作数）
#[mlir::op(
    "x86.ibhf",
    asmfmt = "ibhf",
    mcfmt = "F3 REX.W 0F 1E F8"
)]
#[derive(PartialEq)]
pub struct Ibhf {}
