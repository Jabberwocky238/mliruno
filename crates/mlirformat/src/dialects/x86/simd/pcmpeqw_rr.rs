use super::*;

/// `pcmpeqw`（寄存器、寄存器）
#[mlir::op(
    "x86.pcmpeqw_rr",
    asmfmt = "pcmpeqw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 75 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpeqwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
