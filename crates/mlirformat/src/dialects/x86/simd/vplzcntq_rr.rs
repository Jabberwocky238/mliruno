use super::*;

/// `vplzcntq`（寄存器、寄存器）
#[mlir::op(
    "x86.vplzcntq_rr",
    asmfmt = "vplzcntq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vplzcntq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vplzcntq $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 44 /r(dst, src1) \
        | EVEX.256.66.0F38.W1 44 /r(dst, src1) \
        | EVEX.512.66.0F38.W1 44 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VplzcntqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
