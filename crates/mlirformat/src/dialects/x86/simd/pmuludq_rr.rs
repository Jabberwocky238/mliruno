use super::*;

/// `pmuludq`（寄存器、寄存器）
#[mlir::op(
    "x86.pmuludq_rr",
    asmfmt = "pmuludq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F4 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmuludqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
