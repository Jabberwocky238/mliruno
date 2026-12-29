use super::*;

/// `vpsraq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpsraq_rrr",
    asmfmt = "vpsraq $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vpsraq $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:xmm3 \
        | vpsraq $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:xmm3",
    mcfmt = "EVEX.128.66.0F.W1(src1) E2 /r(dst, src2) \
        | EVEX.256.66.0F.W1(src1) E2 /r(dst, src2) \
        | EVEX.512.66.0F.W1(src1) E2 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpsraqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
