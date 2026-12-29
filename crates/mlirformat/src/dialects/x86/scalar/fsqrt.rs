use super::*;

/// `fsqrt`（无操作数）
#[mlir::op(
    "x86.fsqrt",
    asmfmt = "fsqrt",
    mcfmt = "D9 FA"
)]
#[derive(PartialEq)]
pub struct Fsqrt {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
