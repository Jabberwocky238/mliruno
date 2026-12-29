use super::*;

/// `pcmpgtb`（寄存器、寄存器）
#[mlir::op(
    "x86.pcmpgtb_rr",
    asmfmt = "pcmpgtb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 64 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpgtbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
