use super::*;

/// `vpcompressw`（寄存器、寄存器）
#[mlir::op(
    "x86.vpcompressw_rr",
    asmfmt = "vpcompressw $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpcompressw $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vpcompressw $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 63 /r(src1, dst) \
        | EVEX.256.66.0F38.W1 63 /r(src1, dst) \
        | EVEX.512.66.0F38.W1 63 /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcompresswRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
