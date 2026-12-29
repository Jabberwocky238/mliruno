use super::*;

/// `maxss`（寄存器、寄存器）
#[mlir::op(
    "x86.maxss_rr",
    asmfmt = "maxss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 5F /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MaxssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
