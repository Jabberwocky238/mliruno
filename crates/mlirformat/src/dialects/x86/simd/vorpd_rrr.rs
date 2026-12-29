use super::*;

/// `vorpd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vorpd_rrr",
    asmfmt = "vorpd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vorpd $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vorpd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vorpd $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vorpd $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F.WIG(src1) 56 /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) 56 /r(dst, src2) \
        | EVEX.128.66.0F.W1(src1) 56 /r(dst, src2) \
        | EVEX.256.66.0F.W1(src1) 56 /r(dst, src2) \
        | EVEX.512.66.0F.W1(src1) 56 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VorpdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
