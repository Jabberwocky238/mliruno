use super::*;

/// `vcvtph2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2dq_rr",
    asmfmt = "vcvtph2dq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2dq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2dq $dst:zmm1 {k1}{z}, $src1:ymm2 {er}",
    mcfmt = "EVEX.128.66.MAP5.W0 5B /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 5B /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 5B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2dqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
