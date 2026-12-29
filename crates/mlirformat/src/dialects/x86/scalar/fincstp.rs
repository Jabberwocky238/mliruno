use super::*;

/// `fincstp`（无操作数）
#[mlir::op(
    "x86.fincstp",
    asmfmt = "fincstp",
    mcfmt = "D9 F7"
)]
#[derive(PartialEq)]
pub struct Fincstp {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
