use super::*;

/// `fcos`（无操作数）
#[mlir::op(
    "x86.fcos",
    asmfmt = "fcos",
    mcfmt = "D9 FF"
)]
#[derive(PartialEq)]
pub struct Fcos {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
