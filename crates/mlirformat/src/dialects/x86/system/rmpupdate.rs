use super::*;

/// `rmpupdate`（无操作数）
#[mlir::op(
    "x86.rmpupdate",
    asmfmt = "rmpupdate",
    mcfmt = "F2 0F 01 FE"
)]
#[derive(PartialEq)]
pub struct Rmpupdate {
    pub rax: ValueId,
    pub rcx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
