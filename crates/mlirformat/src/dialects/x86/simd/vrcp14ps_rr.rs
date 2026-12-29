use super::*;

/// `vrcp14ps`（寄存器、寄存器）
#[mlir::op(
    "x86.vrcp14ps_rr",
    asmfmt = "vrcp14ps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vrcp14ps $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vrcp14ps $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W0 4C /r(dst, src1) \
        | EVEX.256.66.0F38.W0 4C /r(dst, src1) \
        | EVEX.512.66.0F38.W0 4C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrcp14psRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
