use super::*;

/// `vcvttpd2udqs`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvttpd2udqs_rr",
    asmfmt = "vcvttpd2udqs $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvttpd2udqs $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvttpd2udqs $dst:xmm1 {k1}{z}, $src1:ymm2 {sae} \
        | vcvttpd2udqs $dst:ymm1 {k1}{z}, $src1:zmm2 {sae}",
    mcfmt = "EVEX.128.MAP5.W1 6C /r(dst, src1) \
        | EVEX.256.MAP5.W1 6C /r(dst, src1) \
        | EVEX.256.MAP5.W1.U0 6C /r(dst, src1) \
        | EVEX.512.MAP5.W1 6C /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttpd2udqsRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
