use super::*;

/// `vdivbf16`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vdivbf16_rrr",
    asmfmt = "vdivbf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vdivbf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vdivbf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.66.MAP5.W0(src1) 5E /r(dst, src2) \
        | EVEX.256.66.MAP5.W0(src1) 5E /r(dst, src2) \
        | EVEX.512.66.MAP5.W0(src1) 5E /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vdivbf16Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
