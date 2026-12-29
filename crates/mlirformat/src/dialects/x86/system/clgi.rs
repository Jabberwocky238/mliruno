use super::*;

/// `clgi`（无操作数）
#[mlir::op(
    "x86.clgi",
    asmfmt = "clgi",
    mcfmt = "0F 01 DD"
)]
#[derive(PartialEq)]
pub struct Clgi {}
