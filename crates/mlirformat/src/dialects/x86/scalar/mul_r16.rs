use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_r16",
    asmfmt = "mul $src1:r16",
    mcfmt = "66 F7 /4(src1) o16"
)]
#[derive(PartialEq)]
pub struct MulR16 {
    pub src1: ValueId,
    pub ax: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
