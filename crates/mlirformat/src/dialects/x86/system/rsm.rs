use super::*;

/// `rsm`（无操作数）
#[mlir::op(
    "x86.rsm",
    asmfmt = "rsm",
    mcfmt = "0F AA"
)]
#[derive(PartialEq)]
pub struct Rsm {}
