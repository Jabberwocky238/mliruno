use super::*;

/// `fprem1`（无操作数）
#[mlir::op(
    "x86.fprem1",
    asmfmt = "fprem1",
    mcfmt = "D9 F5"
)]
#[derive(PartialEq)]
pub struct Fprem1 {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
