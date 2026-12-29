use super::*;

/// `vcvttbf162iubs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttbf162iubs_rr",
    asmfmt = "vcvttbf162iubs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttbf162iubs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttbf162iubs $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F2.MAP5.W0 6A /r(dst, src1) \
        | EVEX.256.F2.MAP5.W0 6A /r(dst, src1) \
        | EVEX.512.F2.MAP5.W0 6A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttbf162iubsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
