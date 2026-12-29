use super::*;

/// `pmaxuw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaxuw_rr",
    asmfmt = "pmaxuw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 3E /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxuwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
