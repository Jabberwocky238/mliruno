use super::*;

/// `vrcpss`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vrcpss_rrr",
    asmfmt = "vrcpss $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) 53 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VrcpssRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
