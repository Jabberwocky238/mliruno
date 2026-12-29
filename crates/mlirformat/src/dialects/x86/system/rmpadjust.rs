use super::*;

/// `rmpadjust`（无操作数）
#[mlir::op(
    "x86.rmpadjust",
    asmfmt = "rmpadjust",
    mcfmt = "F3 0F 01 FE"
)]
#[derive(PartialEq)]
pub struct Rmpadjust {
    pub rax: ValueId,
    pub rcx: ValueId,
    pub rdx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
