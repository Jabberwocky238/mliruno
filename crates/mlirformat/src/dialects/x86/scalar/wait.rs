use super::*;

/// `wait`（无操作数）
#[mlir::op(
    "x86.wait",
    asmfmt = "wait",
    mcfmt = "9B"
)]
#[derive(PartialEq)]
pub struct Wait {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
