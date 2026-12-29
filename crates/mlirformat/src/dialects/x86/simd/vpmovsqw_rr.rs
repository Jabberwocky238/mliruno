use super::*;

/// `vpmovsqw`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovsqw_rr",
    asmfmt = "vpmovsqw $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpmovsqw $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vpmovsqw $dst:xmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 24 /r(src1, dst) \
        | EVEX.256.F3.0F38.W0 24 /r(src1, dst) \
        | EVEX.512.F3.0F38.W0 24 /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovsqwRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
