use super::*;

/// `vroundss`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vroundss_rrri",
    asmfmt = "vroundss $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8",
    mcfmt = "VEX.LIG.66.0F3A.WIG(src1) 0A /r(dst, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VroundssRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
