use super::*;

/// `frndint`（无操作数）
#[mlir::op(
    "x86.frndint",
    asmfmt = "frndint",
    mcfmt = "D9 FC"
)]
#[derive(PartialEq)]
pub struct Frndint {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
