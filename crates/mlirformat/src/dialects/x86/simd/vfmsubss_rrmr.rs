use super::*;

/// `vfmsubss`（寄存器、寄存器、内存、寄存器）
#[mlir::op(
    "x86.vfmsubss_rrmr",
    asmfmt = "vfmsubss $dst:xmm1, $src1:xmm2, $addr:m32, $src2:xmm4",
    mcfmt = "VEX.LIG.66.0F3A.W0(src1) 6E /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfmsubssRrmr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
