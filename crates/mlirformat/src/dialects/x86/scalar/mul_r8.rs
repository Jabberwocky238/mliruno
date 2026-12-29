use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_r8",
    asmfmt = "mul $src1:r8",
    mcfmt = "F6 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulR8 {
    pub src1: ValueId,
    pub al: ValueId,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
