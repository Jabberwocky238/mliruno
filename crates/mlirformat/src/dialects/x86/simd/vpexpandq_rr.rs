use super::*;

/// `vpexpandq`（寄存器、寄存器）
#[mlir::op(
    "x86.vpexpandq_rr",
    asmfmt = "vpexpandq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpexpandq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vpexpandq $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 89 /r(dst, src1) \
        | EVEX.256.66.0F38.W1 89 /r(dst, src1) \
        | EVEX.512.66.0F38.W1 89 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpexpandqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
