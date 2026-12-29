use super::*;

/// `fld1`（无操作数）
#[mlir::op(
    "x86.fld1",
    asmfmt = "fld1",
    mcfmt = "D9 E8"
)]
#[derive(PartialEq)]
pub struct Fld1 {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
