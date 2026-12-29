use super::*;

/// `fsincos`（无操作数）
#[mlir::op(
    "x86.fsincos",
    asmfmt = "fsincos",
    mcfmt = "D9 FB"
)]
#[derive(PartialEq)]
pub struct Fsincos {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
