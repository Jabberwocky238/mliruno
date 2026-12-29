use super::*;

/// `vcvttph2uqq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttph2uqq_rr",
    asmfmt = "vcvttph2uqq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttph2uqq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvttph2uqq $dst:zmm1 {k1}{z}, $src1:xmm2 {sae}",
    mcfmt = "EVEX.128.66.MAP5.W0 78 /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 78 /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 78 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttph2uqqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
