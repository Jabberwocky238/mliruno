use super::*;

/// `sysexitq`（无操作数）
#[mlir::op(
    "x86.sysexitq",
    asmfmt = "sysexitq",
    mcfmt = "REX.W 0F 35"
)]
#[derive(PartialEq)]
pub struct Sysexitq {}
