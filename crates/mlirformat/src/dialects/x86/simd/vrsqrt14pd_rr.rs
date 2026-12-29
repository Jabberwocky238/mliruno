use super::*;

/// `vrsqrt14pd`（寄存器、寄存器）
#[mlir::op(
    "x86.vrsqrt14pd_rr",
    asmfmt = "vrsqrt14pd $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vrsqrt14pd $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vrsqrt14pd $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.66.0F38.W1 4E /r(dst, src1) \
        | EVEX.256.66.0F38.W1 4E /r(dst, src1) \
        | EVEX.512.66.0F38.W1 4E /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt14pdRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
