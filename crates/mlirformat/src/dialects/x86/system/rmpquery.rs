use super::*;

/// `rmpquery`（无操作数）
#[mlir::op(
    "x86.rmpquery",
    asmfmt = "rmpquery",
    mcfmt = "F3 0F 01 FD"
)]
#[derive(PartialEq)]
pub struct Rmpquery {
    pub rax: ValueId,
    pub rdx: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rcx_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
