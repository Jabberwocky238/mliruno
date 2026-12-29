use super::*;

/// `vrsqrtbf16`（寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrtbf16_rr",
    asmfmt = "vrsqrtbf16 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vrsqrtbf16 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vrsqrtbf16 $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.MAP6.W0 4E /r(dst, src1) \
        | EVEX.256.MAP6.W0 4E /r(dst, src1) \
        | EVEX.512.MAP6.W0 4E /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrtbf16Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
