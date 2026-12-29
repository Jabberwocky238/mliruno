use super::*;

/// `fldl2t`（无操作数）
#[mlir::op(
    "x86.fldl2t",
    asmfmt = "fldl2t",
    mcfmt = "D9 E9"
)]
#[derive(PartialEq)]
pub struct Fldl2t {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
