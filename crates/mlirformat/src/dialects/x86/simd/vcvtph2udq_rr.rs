use super::*;

/// `vcvtph2udq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2udq_rr",
    asmfmt = "vcvtph2udq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2udq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2udq $dst:zmm1 {k1}{z}, $src1:ymm2 {er}",
    mcfmt = "EVEX.128.MAP5.W0 79 /r(dst, src1) \
        | EVEX.256.MAP5.W0 79 /r(dst, src1) \
        | EVEX.512.MAP5.W0 79 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2udqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
