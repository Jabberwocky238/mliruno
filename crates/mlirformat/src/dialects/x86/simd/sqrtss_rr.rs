use super::*;

/// `sqrtss`（寄存器、寄存器）
#[mlir::op(
    "x86.sqrtss_rr",
    asmfmt = "sqrtss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 51 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SqrtssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
