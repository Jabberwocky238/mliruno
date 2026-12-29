use super::*;

/// `vmovntpd`（内存、寄存器）
#[mlir::op(
    "x86.vmovntpd_mr",
    asmfmt = "vmovntpd $addr:m128, $src1:xmm2 \
        | vmovntpd $addr:m256, $src1:ymm2 \
        | vmovntpd $addr:m128, $src1:xmm2 \
        | vmovntpd $addr:m256, $src1:ymm2 \
        | vmovntpd $addr:m512, $src1:zmm2",
    mcfmt = "VEX.128.66.0F.WIG 2B /r(src1, addr) \
        | VEX.256.66.0F.WIG 2B /r(src1, addr) \
        | EVEX.128.66.0F.W1 2B /r(src1, addr) \
        | EVEX.256.66.0F.W1 2B /r(src1, addr) \
        | EVEX.512.66.0F.W1 2B /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovntpdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
