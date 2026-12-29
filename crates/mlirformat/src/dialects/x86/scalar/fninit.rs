use super::*;

/// `fninit`（无操作数）
#[mlir::op(
    "x86.fninit",
    asmfmt = "fninit",
    mcfmt = "DB E3"
)]
#[derive(PartialEq)]
pub struct Fninit {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
