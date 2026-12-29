use super::*;

/// `pand`（寄存器、寄存器）
#[mlir::op(
    "x86.pand_rr",
    asmfmt = "pand $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F DB /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PandRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
