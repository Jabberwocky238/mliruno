use super::*;

/// `vbroadcastf32x2`（寄存器、寄存器）
#[mlir::op(
    "x86.vbroadcastf32x2_rr",
    asmfmt = "vbroadcastf32x2 $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vbroadcastf32x2 $dst:zmm1 {k1}{z}, $src1:xmm2",
    mcfmt = "EVEX.256.66.0F38.W0 19 /r(dst, src1) \
        | EVEX.512.66.0F38.W0 19 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcastf32x2Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
