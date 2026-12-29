use super::*;

/// `vpbroadcastq`（寄存器、寄存器）
#[mlir::op(
    "x86.vpbroadcastq_rr",
    asmfmt = "vpbroadcastq $dst:xmm1, $src1:xmm2 \
        | vpbroadcastq $dst:ymm1, $src1:xmm2 \
        | vpbroadcastq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpbroadcastq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vpbroadcastq $dst:zmm1 {k1}{z}, $src1:xmm2",
    mcfmt = "VEX.128.66.0F38.W0 59 /r(dst, src1) \
        | VEX.256.66.0F38.W0 59 /r(dst, src1) \
        | EVEX.128.66.0F38.W1 59 /r(dst, src1) \
        | EVEX.256.66.0F38.W1 59 /r(dst, src1) \
        | EVEX.512.66.0F38.W1 59 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpbroadcastqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
