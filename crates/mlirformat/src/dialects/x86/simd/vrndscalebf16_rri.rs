use super::*;

/// `vrndscalebf16`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vrndscalebf16_rri",
    asmfmt = "vrndscalebf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $imm:imm8 \
        | vrndscalebf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vrndscalebf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.128.F2.0F3A.W0 08 /r(dst, src1) ib(imm) \
        | EVEX.256.F2.0F3A.W0 08 /r(dst, src1) ib(imm) \
        | EVEX.512.F2.0F3A.W0 08 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrndscalebf16Rri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
