use super::*;

/// `vpconflictq`（寄存器、寄存器）
#[mlir::op(
    "x86.vpconflictq_rr",
    asmfmt = "vpconflictq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpconflictq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vpconflictq $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 C4 /r(dst, src1) \
        | EVEX.256.66.0F38.W1 C4 /r(dst, src1) \
        | EVEX.512.66.0F38.W1 C4 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpconflictqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
