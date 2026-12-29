use super::*;

/// `pcmpeqb`（寄存器、寄存器）
#[mlir::op(
    "x86.pcmpeqb_rr",
    asmfmt = "pcmpeqb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 74 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpeqbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
