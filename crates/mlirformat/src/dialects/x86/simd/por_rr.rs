use super::*;

/// `por`（寄存器、寄存器）
#[mlir::op(
    "x86.por_rr",
    asmfmt = "por $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F EB /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PorRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
