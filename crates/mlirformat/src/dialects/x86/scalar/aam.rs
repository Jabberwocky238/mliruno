use super::*;

/// `aam`（无操作数）
#[mlir::op(
    "x86.aam",
    asmfmt = "aam",
    mcfmt = "D4 0A N.E."
)]
#[derive(PartialEq)]
pub struct Aam {
    pub al: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
