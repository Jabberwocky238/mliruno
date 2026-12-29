use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_evex_r32",
    asmfmt = "{evex} mul $src1:r32",
    mcfmt = "EVEX.128.MAP4.W0 F7 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulEvexR32 {
    pub src1: ValueId,
    pub eax: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
