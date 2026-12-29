use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_r32",
    asmfmt = "mul $src1:r32",
    mcfmt = "F7 /4(src1) o32"
)]
#[derive(PartialEq)]
pub struct MulR32 {
    pub src1: ValueId,
    pub eax: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
