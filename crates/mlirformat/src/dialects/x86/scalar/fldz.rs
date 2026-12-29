use super::*;

/// `fldz`（无操作数）
#[mlir::op(
    "x86.fldz",
    asmfmt = "fldz",
    mcfmt = "D9 EE"
)]
#[derive(PartialEq)]
pub struct Fldz {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
