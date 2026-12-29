use super::*;

/// `fyl2xp1`（无操作数）
#[mlir::op(
    "x86.fyl2xp1",
    asmfmt = "fyl2xp1",
    mcfmt = "D9 F9"
)]
#[derive(PartialEq)]
pub struct Fyl2xp1 {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
