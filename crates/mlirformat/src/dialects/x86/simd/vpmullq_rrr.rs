use super::*;

/// `vpmullq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpmullq_rrr",
    asmfmt = "vpmullq $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vpmullq $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vpmullq $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.66.0F38.W1(src1) 40 /r(dst, src2) \
        | EVEX.256.66.0F38.W1(src1) 40 /r(dst, src2) \
        | EVEX.512.66.0F38.W1(src1) 40 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmullqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
