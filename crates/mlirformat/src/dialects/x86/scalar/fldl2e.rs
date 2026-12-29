use super::*;

/// `fldl2e`（无操作数）
#[mlir::op(
    "x86.fldl2e",
    asmfmt = "fldl2e",
    mcfmt = "D9 EA"
)]
#[derive(PartialEq)]
pub struct Fldl2e {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
