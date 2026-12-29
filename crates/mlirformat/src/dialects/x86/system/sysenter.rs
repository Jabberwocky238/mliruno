use super::*;

/// `sysenter`（无操作数）
#[mlir::op(
    "x86.sysenter",
    asmfmt = "sysenter",
    mcfmt = "0F 34"
)]
#[derive(PartialEq)]
pub struct Sysenter {}
