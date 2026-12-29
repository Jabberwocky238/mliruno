use super::*;

/// `vrsqrtss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrtss_rrr",
    asmfmt = "vrsqrtss $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) 52 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VrsqrtssRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
