use super::*;

/// `vpmovusdw`（内存、寄存器）
#[mlir::op(
    "x86.vpmovusdw_mr",
    asmfmt = "vpmovusdw $addr:m64 {k1}, $src1:xmm2 \
        | vpmovusdw $addr:m128 {k1}, $src1:ymm2 \
        | vpmovusdw $addr:m256 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 13 /r(src1, addr) \
        | EVEX.256.F3.0F38.W0 13 /r(src1, addr) \
        | EVEX.512.F3.0F38.W0 13 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovusdwMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
