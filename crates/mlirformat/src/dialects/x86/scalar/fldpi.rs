use super::*;

/// `fldpi`（无操作数）
#[mlir::op(
    "x86.fldpi",
    asmfmt = "fldpi",
    mcfmt = "D9 EB"
)]
#[derive(PartialEq)]
pub struct Fldpi {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
