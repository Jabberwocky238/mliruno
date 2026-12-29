use super::*;

/// `vmovddup`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovddup_rr",
    asmfmt = "vmovddup $dst:xmm1, $src1:xmm2 \
        | vmovddup $dst:ymm1, $src1:ymm2 \
        | vmovddup $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovddup $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovddup $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "VEX.128.F2.0F.WIG 12 /r(dst, src1) \
        | VEX.256.F2.0F.WIG 12 /r(dst, src1) \
        | EVEX.128.F2.0F.W1 12 /r(dst, src1) \
        | EVEX.256.F2.0F.W1 12 /r(dst, src1) \
        | EVEX.512.F2.0F.W1 12 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovddupRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
