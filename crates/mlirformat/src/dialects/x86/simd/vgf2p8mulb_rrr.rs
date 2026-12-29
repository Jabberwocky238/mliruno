use super::*;

/// `vgf2p8mulb`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vgf2p8mulb_rrr",
    asmfmt = "vgf2p8mulb $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vgf2p8mulb $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vgf2p8mulb $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vgf2p8mulb $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vgf2p8mulb $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F38.W0(src1) CF /r(dst, src2) \
        | VEX.256.66.0F38.W0(src1) CF /r(dst, src2) \
        | EVEX.128.66.0F38.W0(src1) CF /r(dst, src2) \
        | EVEX.256.66.0F38.W0(src1) CF /r(dst, src2) \
        | EVEX.512.66.0F38.W0(src1) CF /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vgf2p8mulbRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
