use super::*;

/// `vptestnmb`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vptestnmb_rrr",
    asmfmt = "vptestnmb $dst:k1 {k1}, $src1:xmm2, $src2:xmm3 \
        | vptestnmb $dst:k1 {k1}, $src1:ymm2, $src2:ymm3 \
        | vptestnmb $dst:k1 {k1}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.F3.0F38.W0(src1) 26 /r(dst, src2) \
        | EVEX.256.F3.0F38.W0(src1) 26 /r(dst, src2) \
        | EVEX.512.F3.0F38.W0(src1) 26 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VptestnmbRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
