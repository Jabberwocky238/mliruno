use super::*;

/// `vmovups`（内存、寄存器）
#[mlir::op(
    "x86.vmovups_mr",
    asmfmt = "vmovups $addr:m128, $src1:xmm2 \
        | vmovups $addr:m256, $src1:ymm2 \
        | vmovups $addr:m128 {k1}, $src1:xmm2 \
        | vmovups $addr:m256 {k1}, $src1:ymm2 \
        | vmovups $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "VEX.128.0F.WIG 11 /r(src1, addr) \
        | VEX.256.0F.WIG 11 /r(src1, addr) \
        | EVEX.128.0F.W0 11 /r(src1, addr) \
        | EVEX.256.0F.W0 11 /r(src1, addr) \
        | EVEX.512.0F.W0 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovupsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
