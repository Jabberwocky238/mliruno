use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_evex_r16",
    asmfmt = "{evex} mul $src1:r16",
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulEvexR16 {
    pub src1: ValueId,
    pub ax: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
