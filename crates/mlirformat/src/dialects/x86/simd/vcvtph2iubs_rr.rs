use super::*;

/// `vcvtph2iubs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2iubs_rr",
    asmfmt = "vcvtph2iubs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2iubs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtph2iubs $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.MAP5.W0 6B /r(dst, src1) \
        | EVEX.256.MAP5.W0 6B /r(dst, src1) \
        | EVEX.512.MAP5.W0 6B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2iubsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
