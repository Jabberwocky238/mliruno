use super::*;

/// `vpcompressq`（寄存器、寄存器）
#[mlir::op(
    "x86.vpcompressq_rr",
    asmfmt = "vpcompressq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpcompressq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vpcompressq $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 8B /r(src1, dst) \
        | EVEX.256.66.0F38.W1 8B /r(src1, dst) \
        | EVEX.512.66.0F38.W1 8B /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcompressqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
