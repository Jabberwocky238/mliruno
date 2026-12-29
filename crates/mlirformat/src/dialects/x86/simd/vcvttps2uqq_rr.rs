use super::*;

/// `vcvttps2uqq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttps2uqq_rr",
    asmfmt = "vcvttps2uqq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2uqq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2uqq $dst:zmm1 {k1}{z}, $src1:ymm2 {sae}",
    mcfmt = "EVEX.128.66.0F.W0 78 /r(dst, src1) \
        | EVEX.256.66.0F.W0 78 /r(dst, src1) \
        | EVEX.512.66.0F.W0 78 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2uqqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
