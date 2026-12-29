use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_r64",
    asmfmt = "mul $src1:r64",
    mcfmt = "REX.W F7 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulR64 {
    pub src1: ValueId,
    pub rax: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
