use super::*;

/// `vcompressps`（寄存器、寄存器）
#[mlir::op(
    "x86.vcompressps_rr",
    asmfmt = "vcompressps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcompressps $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcompressps $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W0 8A /r(src1, dst) \
        | EVEX.256.66.0F38.W0 8A /r(src1, dst) \
        | EVEX.512.66.0F38.W0 8A /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcompresspsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
