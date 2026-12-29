use super::*;

/// `sysretq`（无操作数）
#[mlir::op(
    "x86.sysretq",
    asmfmt = "sysretq",
    mcfmt = "REX.W 0F 07"
)]
#[derive(PartialEq)]
pub struct Sysretq {}
