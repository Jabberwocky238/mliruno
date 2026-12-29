use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_nf_r32",
    asmfmt = "{nf} mul $src1:r32",
    mcfmt = "EVEX.128.MAP4.W0.NF F7 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulNfR32 {
    pub src1: ValueId,
    pub eax: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
}
