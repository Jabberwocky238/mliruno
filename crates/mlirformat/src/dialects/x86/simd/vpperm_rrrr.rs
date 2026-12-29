use super::*;

/// `vpperm`（寄存器、寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpperm_rrrr",
    asmfmt = "vpperm $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4 \
        | vpperm $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4",
    mcfmt = "XOP.128.08.W0(src1) A3 /r(dst, src2) /is4(src3) \
        | XOP.128.08.W1(src1) A3 /r(dst, src3) /is4(src2)"
)]
#[derive(PartialEq)]
pub struct VppermRrrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
