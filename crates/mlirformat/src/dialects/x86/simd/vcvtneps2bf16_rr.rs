use super::*;

/// `vcvtneps2bf16`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtneps2bf16_rr",
    asmfmt = "{vex} vcvtneps2bf16 $dst:xmm1, $src1:xmm2 \
        | {vex} vcvtneps2bf16 $dst:xmm1, $src1:ymm2 \
        | vcvtneps2bf16 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtneps2bf16 $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtneps2bf16 $dst:ymm1 {k1}{z}, $src1:zmm2",
    mcfmt = "VEX.128.F3.0F38.W0 72 /r(dst, src1) \
        | VEX.256.F3.0F38.W0 72 /r(dst, src1) \
        | EVEX.128.F3.0F38.W0 72 /r(dst, src1) \
        | EVEX.256.F3.0F38.W0 72 /r(dst, src1) \
        | EVEX.512.F3.0F38.W0 72 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtneps2bf16Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
