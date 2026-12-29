use super::*;

/// `fscale`（无操作数）
#[mlir::op(
    "x86.fscale",
    asmfmt = "fscale",
    mcfmt = "D9 FD"
)]
#[derive(PartialEq)]
pub struct Fscale {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
