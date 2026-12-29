use super::*;

/// `vpbroadcastd`（寄存器、通用寄存器）
#[mlir::op(
    "x86.vpbroadcastd_rg",
    asmfmt = "vpbroadcastd $dst:xmm1 {k1}{z}, $src1:r32 \
        | vpbroadcastd $dst:ymm1 {k1}{z}, $src1:r32 \
        | vpbroadcastd $dst:zmm1 {k1}{z}, $src1:r32",
    mcfmt = "EVEX.128.66.0F38.W0 7C /r(dst, src1) \
        | EVEX.256.66.0F38.W0 7C /r(dst, src1) \
        | EVEX.512.66.0F38.W0 7C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpbroadcastdRg {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
