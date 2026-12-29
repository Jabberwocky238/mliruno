use super::*;

/// `tlbsync`（无操作数）
#[mlir::op(
    "x86.tlbsync",
    asmfmt = "tlbsync",
    mcfmt = "0F 01 FF"
)]
#[derive(PartialEq)]
pub struct Tlbsync {}
