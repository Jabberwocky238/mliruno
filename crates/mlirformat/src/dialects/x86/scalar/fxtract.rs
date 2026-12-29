use super::*;

/// `fxtract`（无操作数）
#[mlir::op(
    "x86.fxtract",
    asmfmt = "fxtract",
    mcfmt = "D9 F4"
)]
#[derive(PartialEq)]
pub struct Fxtract {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
