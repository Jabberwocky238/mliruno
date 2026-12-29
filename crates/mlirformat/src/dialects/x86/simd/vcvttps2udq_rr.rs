use super::*;

/// `vcvttps2udq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttps2udq_rr",
    asmfmt = "vcvttps2udq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2udq $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttps2udq $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.0F.W0 78 /r(dst, src1) \
        | EVEX.256.0F.W0 78 /r(dst, src1) \
        | EVEX.512.0F.W0 78 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2udqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
