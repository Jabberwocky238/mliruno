use super::*;

/// `pmaxud`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaxud_rr",
    asmfmt = "pmaxud $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 3F /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxudRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
