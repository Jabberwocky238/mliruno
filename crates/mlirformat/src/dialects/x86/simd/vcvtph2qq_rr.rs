use super::*;

/// `vcvtph2qq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2qq_rr",
    asmfmt = "vcvtph2qq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2qq $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2qq $dst:zmm1 {k1}{z}, $src1:xmm2 {er}",
    mcfmt = "EVEX.128.66.MAP5.W0 7B /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 7B /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 7B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2qqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
