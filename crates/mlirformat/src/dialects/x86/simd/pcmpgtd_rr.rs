use super::*;

/// `pcmpgtd`（寄存器、寄存器）
#[mlir::op(
    "x86.pcmpgtd_rr",
    asmfmt = "pcmpgtd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 66 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PcmpgtdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
