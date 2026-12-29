use super::*;

/// `vmovdqu32`（内存、寄存器）
#[mlir::op(
    "x86.vmovdqu32_mr",
    asmfmt = "vmovdqu32 $addr:m128 {k1}, $src1:xmm2 \
        | vmovdqu32 $addr:m256 {k1}, $src1:ymm2 \
        | vmovdqu32 $addr:m512 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F.W0 7F /r(src1, addr) \
        | EVEX.256.F3.0F.W0 7F /r(src1, addr) \
        | EVEX.512.F3.0F.W0 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqu32Mr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
