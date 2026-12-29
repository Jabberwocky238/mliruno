use super::*;

/// `pcmpeqq`（寄存器、寄存器）
#[mlir::op(
    "x86.pcmpeqq_rr",
    asmfmt = "pcmpeqq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 29 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpeqqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
