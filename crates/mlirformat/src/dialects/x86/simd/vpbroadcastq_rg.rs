use super::*;

/// `vpbroadcastq`（寄存器、通用寄存器）
#[mlir::op(
    "x86.vpbroadcastq_rg",
    asmfmt = "vpbroadcastq $dst:xmm1 {k1}{z}, $src1:r64 \
        | vpbroadcastq $dst:ymm1 {k1}{z}, $src1:r64 \
        | vpbroadcastq $dst:zmm1 {k1}{z}, $src1:r64",
    mcfmt = "EVEX.128.66.0F38.W1 7C /r(dst, src1) \
        | EVEX.256.66.0F38.W1 7C /r(dst, src1) \
        | EVEX.512.66.0F38.W1 7C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpbroadcastqRg {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
