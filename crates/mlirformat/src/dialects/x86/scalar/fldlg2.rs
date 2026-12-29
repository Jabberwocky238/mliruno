use super::*;

/// `fldlg2`（无操作数）
#[mlir::op(
    "x86.fldlg2",
    asmfmt = "fldlg2",
    mcfmt = "D9 EC"
)]
#[derive(PartialEq)]
pub struct Fldlg2 {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
