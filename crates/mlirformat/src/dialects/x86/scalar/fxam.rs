use super::*;

/// `fxam`（无操作数）
#[mlir::op(
    "x86.fxam",
    asmfmt = "fxam",
    mcfmt = "D9 E5"
)]
#[derive(PartialEq)]
pub struct Fxam {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
