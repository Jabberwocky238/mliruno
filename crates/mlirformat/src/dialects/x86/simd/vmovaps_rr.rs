use super::*;

/// `vmovaps`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovaps_rr",
    asmfmt = "vmovaps $dst:xmm1, $src1:xmm2 \
        | vmovaps $dst:ymm1, $src1:ymm2 \
        | vmovaps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovaps $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovaps $dst:zmm1 {k1}{z}, $src1:zmm2 \
        | vmovaps $dst:xmm1, $src1:xmm2 \
        | vmovaps $dst:ymm1, $src1:ymm2 \
        | vmovaps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vmovaps $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vmovaps $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "VEX.128.0F.WIG 28 /r(dst, src1) \
        | VEX.256.0F.WIG 28 /r(dst, src1) \
        | EVEX.128.0F.W0 28 /r(dst, src1) \
        | EVEX.256.0F.W0 28 /r(dst, src1) \
        | EVEX.512.0F.W0 28 /r(dst, src1) \
        | VEX.128.0F.WIG 29 /r(src1, dst) \
        | VEX.256.0F.WIG 29 /r(src1, dst) \
        | EVEX.128.0F.W0 29 /r(src1, dst) \
        | EVEX.256.0F.W0 29 /r(src1, dst) \
        | EVEX.512.0F.W0 29 /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovapsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
