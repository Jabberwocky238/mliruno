use super::*;

/// `vgetexpph`（寄存器、寄存器）
#[mlir::op(
    "x86.vgetexpph_rr",
    asmfmt = "vgetexpph $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vgetexpph $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vgetexpph $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.66.MAP6.W0 42 /r(dst, src1) \
        | EVEX.256.66.MAP6.W0 42 /r(dst, src1) \
        | EVEX.512.66.MAP6.W0 42 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgetexpphRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
