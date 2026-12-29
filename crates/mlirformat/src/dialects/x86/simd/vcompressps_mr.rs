use super::*;

/// `vcompressps`（内存、寄存器）
#[mlir::op(
    "x86.vcompressps_mr",
    asmfmt = "vcompressps $addr:m128 {k1}, $src1:xmm2 \
        | vcompressps $addr:m256 {k1}, $src1:ymm2 \
        | vcompressps $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W0 8A /r(src1, addr) disp8*4 \
        | EVEX.256.66.0F38.W0 8A /r(src1, addr) disp8*4 \
        | EVEX.512.66.0F38.W0 8A /r(src1, addr) disp8*4",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcompresspsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
