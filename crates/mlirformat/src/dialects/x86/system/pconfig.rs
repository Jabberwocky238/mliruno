use super::*;

/// `pconfig`（无操作数）
#[mlir::op(
    "x86.pconfig",
    asmfmt = "pconfig",
    mcfmt = "0F 01 C5"
)]
#[derive(PartialEq)]
pub struct Pconfig {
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
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
