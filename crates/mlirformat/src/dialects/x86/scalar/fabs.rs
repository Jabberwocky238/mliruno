use super::*;

/// `fabs`（无操作数）
#[mlir::op(
    "x86.fabs",
    asmfmt = "fabs",
    mcfmt = "D9 E1"
)]
#[derive(PartialEq)]
pub struct Fabs {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
