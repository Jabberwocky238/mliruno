use super::*;

/// `aad`（无操作数）
#[mlir::op(
    "x86.aad",
    asmfmt = "aad",
    mcfmt = "D5 0A N.E."
)]
#[derive(PartialEq)]
pub struct Aad {
    pub ax: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
