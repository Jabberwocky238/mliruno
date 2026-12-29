use super::*;

/// `pvalidate`（无操作数）
#[mlir::op(
    "x86.pvalidate",
    asmfmt = "pvalidate",
    mcfmt = "F2 0F 01 FF"
)]
#[derive(PartialEq)]
pub struct Pvalidate64 {
    pub rax: ValueId,
    pub rcx: ValueId,
    pub rdx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
