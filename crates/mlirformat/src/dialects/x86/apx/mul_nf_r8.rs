use super::*;

/// `mul`（寄存器）
#[mlir::op(
    "x86.mul_nf_r8",
    asmfmt = "{nf} mul $src1:r8",
    mcfmt = "EVEX.128.MAP4.W0.NF F6 /4(src1)"
)]
#[derive(PartialEq)]
pub struct MulNfR8 {
    pub src1: ValueId,
    pub al: ValueId,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
}
