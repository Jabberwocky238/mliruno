use super::*;

/// `fpatan`（无操作数）
#[mlir::op(
    "x86.fpatan",
    asmfmt = "fpatan",
    mcfmt = "D9 F3"
)]
#[derive(PartialEq)]
pub struct Fpatan {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
