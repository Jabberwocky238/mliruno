use super::*;

/// `vmovdqu16`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovdqu16_rr",
    asmfmt = "vmovdqu16 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovdqu16 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovdqu16 $dst:zmm1 {k1}{z}, $src1:zmm2 \
        | vmovdqu16 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovdqu16 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovdqu16 $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F2.0F.W1 6F /r(dst, src1) \
        | EVEX.256.F2.0F.W1 6F /r(dst, src1) \
        | EVEX.512.F2.0F.W1 6F /r(dst, src1) \
        | EVEX.128.F2.0F.W1 7F /r(src1, dst) \
        | EVEX.256.F2.0F.W1 7F /r(src1, dst) \
        | EVEX.512.F2.0F.W1 7F /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqu16Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
