use super::*;

/// `vmovdqu8`（内存、寄存器）
#[mlir::op(
    "x86.vmovdqu8_mr",
    asmfmt = "vmovdqu8 $addr:m128 {k1}, $src1:xmm2 \
        | vmovdqu8 $addr:m256 {k1}, $src1:ymm2 \
        | vmovdqu8 $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.F2.0F.W0 7F /r(src1, addr) \
        | EVEX.256.F2.0F.W0 7F /r(src1, addr) \
        | EVEX.512.F2.0F.W0 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqu8Mr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
