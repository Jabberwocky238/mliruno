use super::*;

/// `sfence`（无操作数）
#[mlir::op(
    "x86.sfence",
    asmfmt = "sfence",
    mcfmt = "0F AE F8"
)]
#[derive(PartialEq)]
pub struct Sfence {}
