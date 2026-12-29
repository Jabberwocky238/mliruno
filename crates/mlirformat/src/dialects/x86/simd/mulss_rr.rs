use super::*;

/// `mulss`（寄存器、寄存器）
#[mlir::op(
    "x86.mulss_rr",
    asmfmt = "mulss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 59 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MulssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
