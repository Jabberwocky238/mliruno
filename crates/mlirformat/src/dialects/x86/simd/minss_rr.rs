use super::*;

/// `minss`（寄存器、寄存器）
#[mlir::op(
    "x86.minss_rr",
    asmfmt = "minss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 5D /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MinssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
