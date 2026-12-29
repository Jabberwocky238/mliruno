use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_r32",
    asmfmt = "imul $src1:r32",
    mcfmt = "F7 /5(src1) o32"
)]
#[derive(PartialEq)]
pub struct ImulR32 {
    pub src1: ValueId,
    pub eax: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
