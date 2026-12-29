use super::*;

/// `haddpd`（寄存器、寄存器）
#[mlir::op(
    "x86.haddpd_rr",
    asmfmt = "haddpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 7C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct HaddpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
