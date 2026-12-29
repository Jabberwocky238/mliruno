use super::*;

/// `fchs`（无操作数）
#[mlir::op(
    "x86.fchs",
    asmfmt = "fchs",
    mcfmt = "D9 E0"
)]
#[derive(PartialEq)]
pub struct Fchs {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
