use super::*;

/// `vmovapd`（内存、寄存器）
#[mlir::op(
    "x86.vmovapd_mr",
    asmfmt = "vmovapd $addr:m128, $src1:xmm2 \
        | vmovapd $addr:m256, $src1:ymm2 \
        | vmovapd $addr:m128 {k1}, $src1:xmm2 \
        | vmovapd $addr:m256 {k1}, $src1:ymm2 \
        | vmovapd $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "VEX.128.66.0F.WIG 29 /r(src1, addr) \
        | VEX.256.66.0F.WIG 29 /r(src1, addr) \
        | EVEX.128.66.0F.W1 29 /r(src1, addr) \
        | EVEX.256.66.0F.W1 29 /r(src1, addr) \
        | EVEX.512.66.0F.W1 29 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovapdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
