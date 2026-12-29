use super::*;

/// `fnop`（无操作数）
#[mlir::op(
    "x86.fnop",
    asmfmt = "fnop",
    mcfmt = "D9 D0"
)]
#[derive(PartialEq)]
pub struct Fnop {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
