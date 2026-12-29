use super::*;

/// `pminud`（寄存器、寄存器）
#[mlir::op(
    "x86.pminud_rr",
    asmfmt = "pminud $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 3B /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminudRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
