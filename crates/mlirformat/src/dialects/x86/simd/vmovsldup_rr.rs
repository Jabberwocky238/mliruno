use super::*;

/// `vmovsldup`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovsldup_rr",
    asmfmt = "vmovsldup $dst:xmm1, $src1:xmm2 \
        | vmovsldup $dst:ymm1, $src1:ymm2 \
        | vmovsldup $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovsldup $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovsldup $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "VEX.128.F3.0F.WIG 12 /r(dst, src1) \
        | VEX.256.F3.0F.WIG 12 /r(dst, src1) \
        | EVEX.128.F3.0F.W0 12 /r(dst, src1) \
        | EVEX.256.F3.0F.W0 12 /r(dst, src1) \
        | EVEX.512.F3.0F.W0 12 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovsldupRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
