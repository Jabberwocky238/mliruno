use super::*;

/// `divss`（寄存器、寄存器）
#[mlir::op(
    "x86.divss_rr",
    asmfmt = "divss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 5E /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct DivssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
