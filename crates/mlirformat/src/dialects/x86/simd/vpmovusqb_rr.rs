use super::*;

/// `vpmovusqb`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovusqb_rr",
    asmfmt = "vpmovusqb $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpmovusqb $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vpmovusqb $dst:xmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 12 /r(src1, dst) \
        | EVEX.256.F3.0F38.W0 12 /r(src1, dst) \
        | EVEX.512.F3.0F38.W0 12 /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovusqbRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
