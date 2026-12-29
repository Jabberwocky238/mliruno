use super::*;

/// `vpbroadcastw`（寄存器、通用寄存器）
#[mlir::op(
    "x86.vpbroadcastw_rg",
    asmfmt = "vpbroadcastw $dst:xmm1 {k1}{z}, $src1:r32 \
        | vpbroadcastw $dst:ymm1 {k1}{z}, $src1:r32 \
        | vpbroadcastw $dst:zmm1 {k1}{z}, $src1:r32",
    mcfmt = "EVEX.128.66.0F38.W0 7B /r(dst, src1) \
        | EVEX.256.66.0F38.W0 7B /r(dst, src1) \
        | EVEX.512.66.0F38.W0 7B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpbroadcastwRg {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
