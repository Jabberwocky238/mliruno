use super::*;

/// `fcompp`（无操作数）
#[mlir::op(
    "x86.fcompp",
    asmfmt = "fcompp",
    mcfmt = "DE D9"
)]
#[derive(PartialEq)]
pub struct Fcompp {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
