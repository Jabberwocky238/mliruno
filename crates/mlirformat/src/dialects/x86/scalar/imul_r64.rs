use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_r64",
    asmfmt = "imul $src1:r64",
    mcfmt = "REX.W F7 /5(src1)"
)]
#[derive(PartialEq)]
pub struct ImulR64 {
    pub src1: ValueId,
    pub rax: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
