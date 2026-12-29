use super::*;

/// `vcvttph2w`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttph2w_rr",
    asmfmt = "vcvttph2w $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttph2w $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttph2w $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.66.MAP5.W0 7C /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 7C /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 7C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttph2wRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
