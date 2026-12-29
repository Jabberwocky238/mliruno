use super::*;

/// `vsqrtbf16`（寄存器、寄存器）
#[mlir::op(
    "x86.vsqrtbf16_rr",
    asmfmt = "vsqrtbf16 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vsqrtbf16 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vsqrtbf16 $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.MAP5.W0 51 /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 51 /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 51 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vsqrtbf16Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
