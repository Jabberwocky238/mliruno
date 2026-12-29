use super::*;

/// `vcvtne2ps2bf16`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vcvtne2ps2bf16_rrr",
    asmfmt = "vcvtne2ps2bf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vcvtne2ps2bf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vcvtne2ps2bf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.F2.0F38.W0(src1) 72 /r(dst, src2) \
        | EVEX.256.F2.0F38.W0(src1) 72 /r(dst, src2) \
        | EVEX.512.F2.0F38.W0(src1) 72 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtne2ps2bf16Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
