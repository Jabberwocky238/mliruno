use super::*;

/// `vrcpph`（寄存器、寄存器）
#[mlir::op(
    "x86.vrcpph_rr",
    asmfmt = "vrcpph $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vrcpph $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vrcpph $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.MAP6.W0 4C /r(dst, src1) \
        | EVEX.256.66.MAP6.W0 4C /r(dst, src1) \
        | EVEX.512.66.MAP6.W0 4C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrcpphRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
