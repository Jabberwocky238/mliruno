use super::*;

/// `vrsqrtph`（寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrtph_rr",
    asmfmt = "vrsqrtph $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vrsqrtph $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vrsqrtph $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.MAP6.W0 4E /r(dst, src1) \
        | EVEX.256.66.MAP6.W0 4E /r(dst, src1) \
        | EVEX.512.66.MAP6.W0 4E /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrsqrtphRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
