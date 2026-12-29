use super::*;

/// `psmash`（无操作数）
#[mlir::op(
    "x86.psmash",
    asmfmt = "psmash",
    mcfmt = "F3 0F 01 FF"
)]
#[derive(PartialEq)]
pub struct Psmash {
    pub rax: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
