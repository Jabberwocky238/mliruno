use super::*;

/// `vcvtph2uw`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtph2uw_rr",
    asmfmt = "vcvtph2uw $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtph2uw $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvtph2uw $dst:zmm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.MAP5.W0 7D /r(dst, src1) \
        | EVEX.256.MAP5.W0 7D /r(dst, src1) \
        | EVEX.512.MAP5.W0 7D /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2uwRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
