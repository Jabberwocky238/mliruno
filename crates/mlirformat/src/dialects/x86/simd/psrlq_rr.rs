use super::*;

/// `psrlq`（寄存器、寄存器）
#[mlir::op(
    "x86.psrlq_rr",
    asmfmt = "psrlq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F D3 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsrlqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
