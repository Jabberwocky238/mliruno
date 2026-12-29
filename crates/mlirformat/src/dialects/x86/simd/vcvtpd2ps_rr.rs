use super::*;

/// `vcvtpd2ps`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtpd2ps_rr",
    asmfmt = "vcvtpd2ps $dst:xmm1, $src1:xmm2 \
        | vcvtpd2ps $dst:xmm1, $src1:ymm2 \
        | vcvtpd2ps $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtpd2ps $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtpd2ps $dst:ymm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "VEX.128.66.0F.WIG 5A /r(dst, src1) \
        | VEX.256.66.0F.WIG 5A /r(dst, src1) \
        | EVEX.128.66.0F.W1 5A /r(dst, src1) \
        | EVEX.256.66.0F.W1 5A /r(dst, src1) \
        | EVEX.512.66.0F.W1 5A /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtpd2psRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
