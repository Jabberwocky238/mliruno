use super::*;

/// `vcvttph2uw`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttph2uw_rr",
    asmfmt = "vcvttph2uw $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttph2uw $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttph2uw $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.MAP5.W0 7C /r(dst, src1) \
        | EVEX.256.MAP5.W0 7C /r(dst, src1) \
        | EVEX.512.MAP5.W0 7C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttph2uwRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
