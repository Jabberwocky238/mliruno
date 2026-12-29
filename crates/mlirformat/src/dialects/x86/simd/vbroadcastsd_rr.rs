use super::*;

/// `vbroadcastsd`（寄存器、寄存器）
#[mlir::op(
    "x86.vbroadcastsd_rr",
    asmfmt = "vbroadcastsd $dst:ymm1, $src1:xmm2 \
        | vbroadcastsd $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vbroadcastsd $dst:zmm1 {k1}{z}, $src1:xmm2",
    mcfmt = "VEX.256.66.0F38.W0 19 /r(dst, src1) \
        | EVEX.256.66.0F38.W1 19 /r(dst, src1) \
        | EVEX.512.66.0F38.W1 19 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VbroadcastsdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
