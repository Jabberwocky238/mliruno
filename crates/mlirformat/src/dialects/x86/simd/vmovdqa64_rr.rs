use super::*;

/// `vmovdqa64`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovdqa64_rr",
    asmfmt = "vmovdqa64 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovdqa64 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovdqa64 $dst:zmm1 {k1}{z}, $src1:zmm2 \
        | vmovdqa64 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovdqa64 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovdqa64 $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F.W1 6F /r(dst, src1) \
        | EVEX.256.66.0F.W1 6F /r(dst, src1) \
        | EVEX.512.66.0F.W1 6F /r(dst, src1) \
        | EVEX.128.66.0F.W1 7F /r(src1, dst) \
        | EVEX.256.66.0F.W1 7F /r(src1, dst) \
        | EVEX.512.66.0F.W1 7F /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqa64Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
