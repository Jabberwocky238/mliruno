use super::*;

/// `psrad`（寄存器、寄存器）
#[mlir::op(
    "x86.psrad_rr",
    asmfmt = "psrad $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E2 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsradRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
