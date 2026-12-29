use super::*;

/// `vmovntps`（内存、寄存器）
#[mlir::op(
    "x86.vmovntps_mr",
    asmfmt = "vmovntps $addr:m128, $src1:xmm2 \
        | vmovntps $addr:m256, $src1:ymm2 \
        | vmovntps $addr:m128, $src1:xmm2 \
        | vmovntps $addr:m256, $src1:ymm2 \
        | vmovntps $addr:m512, $src1:zmm2",
    mcfmt = "VEX.128.0F.WIG 2B /r(src1, addr) \
        | VEX.256.0F.WIG 2B /r(src1, addr) \
        | EVEX.128.0F.W0 2B /r(src1, addr) \
        | EVEX.256.0F.W0 2B /r(src1, addr) \
        | EVEX.512.0F.W0 2B /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovntpsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
