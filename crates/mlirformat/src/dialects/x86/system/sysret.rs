use super::*;

/// `sysret`（无操作数）
#[mlir::op(
    "x86.sysret",
    asmfmt = "sysret",
    mcfmt = "0F 07"
)]
#[derive(PartialEq)]
pub struct Sysret {}
