use super::*;

/// `psubq`（寄存器、寄存器）
#[mlir::op(
    "x86.psubq_rr",
    asmfmt = "psubq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F FB /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
