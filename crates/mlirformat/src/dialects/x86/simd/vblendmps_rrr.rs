use super::*;

/// `vblendmps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vblendmps_rrr",
    asmfmt = "vblendmps $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vblendmps $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vblendmps $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.66.0F38.W0(src1) 65 /r(dst, src2) \
        | EVEX.256.66.0F38.W0(src1) 65 /r(dst, src2) \
        | EVEX.512.66.0F38.W0(src1) 65 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VblendmpsRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
