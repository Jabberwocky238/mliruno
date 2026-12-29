use super::*;

/// `vpmacswd`（寄存器、寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpmacswd_rrrr",
    asmfmt = "vpmacswd $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4",
    mcfmt = "XOP.128.08.W0(src1) 96 /r(dst, src2) /is4(src3)"
)]
#[derive(PartialEq)]
pub struct VpmacswdRrrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Vreg,
}
