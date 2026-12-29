use super::*;

/// `vcvttps2qqs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttps2qqs_rr",
    asmfmt = "vcvttps2qqs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2qqs $dst:ymm1 {k1}{z}, $src1:xmm2 \
        | vcvttps2qqs $dst:ymm1 {k1}{z}, $src1:xmm2 {sae} \
        | vcvttps2qqs $dst:zmm1 {k1}{z}, $src1:ymm2 {sae}",
    mcfmt = "EVEX.128.66.MAP5.W0 6D /r(dst, src1) \
        | EVEX.256.66.MAP5.W0 6D /r(dst, src1) \
        | EVEX.256.66.MAP5.W0.U0 6D /r(dst, src1) \
        | EVEX.512.66.MAP5.W0 6D /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2qqsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
