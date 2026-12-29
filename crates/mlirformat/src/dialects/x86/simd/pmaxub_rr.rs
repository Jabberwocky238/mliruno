use super::*;

/// `pmaxub`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaxub_rr",
    asmfmt = "pmaxub $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F DE /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxubRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
