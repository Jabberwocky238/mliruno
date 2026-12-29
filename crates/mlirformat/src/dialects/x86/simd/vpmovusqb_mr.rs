use super::*;

/// `vpmovusqb`（内存、寄存器）
#[mlir::op(
    "x86.vpmovusqb_mr",
    asmfmt = "vpmovusqb $addr:m16 {k1}, $src1:xmm2 \
        | vpmovusqb $addr:m32 {k1}, $src1:ymm2 \
        | vpmovusqb $addr:m64 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 12 /r(src1, addr) \
        | EVEX.256.F3.0F38.W0 12 /r(src1, addr) \
        | EVEX.512.F3.0F38.W0 12 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovusqbMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
