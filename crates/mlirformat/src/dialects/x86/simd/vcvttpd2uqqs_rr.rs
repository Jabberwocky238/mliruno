use super::*;

/// `vcvttpd2uqqs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttpd2uqqs_rr",
    asmfmt = "vcvttpd2uqqs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttpd2uqqs $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vcvttpd2uqqs $dst:ymm1 {k1}{z}, $src1:ymm2 {sae} \
        | vcvttpd2uqqs $dst:zmm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.66.MAP5.W1 6C /r(dst, src1) \
        | EVEX.256.66.MAP5.W1 6C /r(dst, src1) \
        | EVEX.256.66.MAP5.W1.U0 6C /r(dst, src1) \
        | EVEX.512.66.MAP5.W1 6C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttpd2uqqsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
