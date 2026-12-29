use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_nf_r16",
    asmfmt = "{nf} mul $src1:r16",
    mcfmt = "EVEX.128.66.MAP4.W0.NF F7 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulNfR16 {
    pub src1: ValueId,
    pub ax: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
}
