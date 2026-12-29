use super::*;

/// `pavgb`（寄存器、寄存器）
#[mlir::op(
    "x86.pavgb_rr",
    asmfmt = "pavgb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E0 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PavgbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
