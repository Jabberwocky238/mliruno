use super::*;

/// `vbroadcasti32x2`（寄存器、寄存器）
#[mlir::op(
    "x86.vbroadcasti32x2_rr",
    asmfmt = "vbroadcasti32x2 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vbroadcasti32x2 $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vbroadcasti32x2 $dst:zmm1 {k1}{z}, $src1:xmm2",
    mcfmt = "EVEX.128.66.0F38.W0 59 /r(dst, src1) \
        | EVEX.256.66.0F38.W0 59 /r(dst, src1) \
        | EVEX.512.66.0F38.W0 59 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcasti32x2Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
