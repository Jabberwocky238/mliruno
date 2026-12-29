use super::*;

/// `fnclex`（无操作数）
#[mlir::op(
    "x86.fnclex",
    asmfmt = "fnclex",
    mcfmt = "DB E2"
)]
#[derive(PartialEq)]
pub struct Fnclex {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
