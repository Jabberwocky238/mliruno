use super::*;

/// `vunpcklps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vunpcklps_rrr",
    asmfmt = "vunpcklps $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vunpcklps $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vunpcklps $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vunpcklps $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vunpcklps $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.0F.WIG(src1) 14 /r(dst, src2) \
        | VEX.256.0F.WIG(src1) 14 /r(dst, src2) \
        | EVEX.128.0F.W0(src1) 14 /r(dst, src2) \
        | EVEX.256.0F.W0(src1) 14 /r(dst, src2) \
        | EVEX.512.0F.W0(src1) 14 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VunpcklpsRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
