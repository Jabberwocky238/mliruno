use super::*;

/// `vpmuldq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpmuldq_rrr",
    asmfmt = "vpmuldq $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpmuldq $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vpmuldq $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vpmuldq $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vpmuldq $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 28 /r(dst, src2) \
        | VEX.256.66.0F38.WIG(src1) 28 /r(dst, src2) \
        | EVEX.128.66.0F38.W1(src1) 28 /r(dst, src2) \
        | EVEX.256.66.0F38.W1(src1) 28 /r(dst, src2) \
        | EVEX.512.66.0F38.W1(src1) 28 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmuldqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
