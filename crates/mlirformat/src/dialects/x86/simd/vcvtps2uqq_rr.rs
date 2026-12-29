use super::*;

/// `vcvtps2uqq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtps2uqq_rr",
    asmfmt = "vcvtps2uqq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtps2uqq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtps2uqq $dst:zmm1 {k1}{z}, $src1:ymm2 {er}",
    mcfmt = "EVEX.128.66.0F.W0 79 /r(dst, src1) \
        | EVEX.256.66.0F.W0 79 /r(dst, src1) \
        | EVEX.512.66.0F.W0 79 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2uqqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
