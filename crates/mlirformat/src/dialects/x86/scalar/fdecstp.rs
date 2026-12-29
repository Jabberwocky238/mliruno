use super::*;

/// `fdecstp`（无操作数）
#[mlir::op(
    "x86.fdecstp",
    asmfmt = "fdecstp",
    mcfmt = "D9 F6"
)]
#[derive(PartialEq)]
pub struct Fdecstp {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
