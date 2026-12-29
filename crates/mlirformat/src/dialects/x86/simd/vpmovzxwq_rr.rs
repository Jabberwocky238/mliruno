use super::*;

/// `vpmovzxwq`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovzxwq_rr",
    asmfmt = "vpmovzxwq $dst:xmm1, $src1:xmm2 \
        | vpmovzxwq $dst:ymm1, $src1:xmm2 \
        | vpmovzxwq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpmovzxwq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vpmovzxwq $dst:zmm1 {k1}{z}, $src1:xmm2",
    mcfmt = "VEX.128.66.0F38.WIG 34 /r(dst, src1) \
        | VEX.256.66.0F38.WIG 34 /r(dst, src1) \
        | EVEX.128.66.0F38.W0 34 /r(dst, src1) \
        | EVEX.256.66.0F38.W0 34 /r(dst, src1) \
        | EVEX.512.66.0F38.W0 34 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovzxwqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
