use super::*;

/// `pmaxsd`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaxsd_rr",
    asmfmt = "pmaxsd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 3D /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
