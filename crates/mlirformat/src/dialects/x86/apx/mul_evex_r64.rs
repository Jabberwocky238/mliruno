use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_evex_r64",
    asmfmt = "{evex} mul $src1:r64",
    mcfmt = "EVEX.128.MAP4.W1 F7 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulEvexR64 {
    pub src1: ValueId,
    pub rax: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
