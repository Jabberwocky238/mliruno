use super::*;

/// `vcvtph2bf8s`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2bf8s_rr",
    asmfmt = "vcvtph2bf8s $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2bf8s $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtph2bf8s $dst:ymm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.MAP5.W0 74 /r(dst, src1) \
        | EVEX.256.F3.MAP5.W0 74 /r(dst, src1) \
        | EVEX.512.F3.MAP5.W0 74 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2bf8sRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
