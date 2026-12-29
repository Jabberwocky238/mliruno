use super::*;

/// `fyl2x`（无操作数）
#[mlir::op(
    "x86.fyl2x",
    asmfmt = "fyl2x",
    mcfmt = "D9 F1"
)]
#[derive(PartialEq)]
pub struct Fyl2x {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
