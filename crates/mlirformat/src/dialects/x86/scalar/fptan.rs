use super::*;

/// `fptan`（无操作数）
#[mlir::op(
    "x86.fptan",
    asmfmt = "fptan",
    mcfmt = "D9 F2"
)]
#[derive(PartialEq)]
pub struct Fptan {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
