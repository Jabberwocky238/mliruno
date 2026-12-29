use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_r8",
    asmfmt = "imul $src1:r8",
    mcfmt = "F6 /5(src1)"
)]
#[derive(PartialEq)]
pub struct ImulR8 {
    pub src1: ValueId,
    pub al: ValueId,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
