use super::*;

/// `vmovdqu8`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovdqu8_rr",
    asmfmt = "vmovdqu8 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovdqu8 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovdqu8 $dst:zmm1 {k1}{z}, $src1:zmm2 \
        | vmovdqu8 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovdqu8 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovdqu8 $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F2.0F.W0 6F /r(dst, src1) \
        | EVEX.256.F2.0F.W0 6F /r(dst, src1) \
        | EVEX.512.F2.0F.W0 6F /r(dst, src1) \
        | EVEX.128.F2.0F.W0 7F /r(src1, dst) \
        | EVEX.256.F2.0F.W0 7F /r(src1, dst) \
        | EVEX.512.F2.0F.W0 7F /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqu8Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
