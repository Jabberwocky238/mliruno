use super::*;

/// `vcvtps2udq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtps2udq_rr",
    asmfmt = "vcvtps2udq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtps2udq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtps2udq $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.0F.W0 79 /r(dst, src1) \
        | EVEX.256.0F.W0 79 /r(dst, src1) \
        | EVEX.512.0F.W0 79 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2udqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
