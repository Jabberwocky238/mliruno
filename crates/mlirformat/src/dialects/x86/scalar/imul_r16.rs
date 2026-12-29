use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_r16",
    asmfmt = "imul $src1:r16",
    mcfmt = "66 F7 /5(src1) o16"
)]
#[derive(PartialEq)]
pub struct ImulR16 {
    pub src1: ValueId,
    pub ax: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
