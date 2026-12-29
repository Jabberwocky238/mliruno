use super::*;

/// `getsec`（无操作数）
#[mlir::op(
    "x86.getsec",
    asmfmt = "getsec",
    mcfmt = "0F 37"
)]
#[derive(PartialEq)]
pub struct Getsec {
    pub rax: ValueId,
    pub rbx: ValueId,
    pub rcx: ValueId,
    pub rdx: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rbx_out: Gpr,
    #[dtype]
    pub rcx_out: Gpr,
}
