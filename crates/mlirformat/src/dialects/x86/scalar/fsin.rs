use super::*;

/// `fsin`（无操作数）
#[mlir::op(
    "x86.fsin",
    asmfmt = "fsin",
    mcfmt = "D9 FE"
)]
#[derive(PartialEq)]
pub struct Fsin {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
