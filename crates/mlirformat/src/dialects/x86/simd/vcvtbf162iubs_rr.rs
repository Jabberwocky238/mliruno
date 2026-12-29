use super::*;

/// `vcvtbf162iubs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtbf162iubs_rr",
    asmfmt = "vcvtbf162iubs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtbf162iubs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtbf162iubs $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F2.MAP5.W0 6B /r(dst, src1) \
        | EVEX.256.F2.MAP5.W0 6B /r(dst, src1) \
        | EVEX.512.F2.MAP5.W0 6B /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtbf162iubsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
