use super::*;

/// `lfence`（无操作数）
#[mlir::op(
    "x86.lfence",
    asmfmt = "lfence",
    mcfmt = "0F AE E8"
)]
#[derive(PartialEq)]
pub struct Lfence {}
