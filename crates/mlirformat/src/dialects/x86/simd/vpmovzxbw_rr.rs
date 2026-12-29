use super::*;

/// `vpmovzxbw`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovzxbw_rr",
    asmfmt = "vpmovzxbw $dst:xmm1, $src1:xmm2 \
        | vpmovzxbw $dst:ymm1, $src1:xmm2 \
        | vpmovzxbw $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpmovzxbw $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vpmovzxbw $dst:zmm1 {k1}{z}, $src1:ymm2",
    mcfmt = "VEX.128.66.0F38.WIG 30 /r(dst, src1) \
        | VEX.256.66.0F38.WIG 30 /r(dst, src1) \
        | EVEX.128.66.0F38.W0 30 /r(dst, src1) \
        | EVEX.256.66.0F38.W0 30 /r(dst, src1) \
        | EVEX.512.66.0F38.W0 30 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovzxbwRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
