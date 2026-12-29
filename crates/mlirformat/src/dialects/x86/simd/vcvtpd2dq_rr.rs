use super::*;

/// `vcvtpd2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtpd2dq_rr",
    asmfmt = "vcvtpd2dq $dst:xmm1, $src1:xmm2 \
        | vcvtpd2dq $dst:xmm1, $src1:ymm2 \
        | vcvtpd2dq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtpd2dq $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtpd2dq $dst:ymm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "VEX.128.F2.0F.WIG E6 /r(dst, src1) \
        | VEX.256.F2.0F.WIG E6 /r(dst, src1) \
        | EVEX.128.F2.0F.W1 E6 /r(dst, src1) \
        | EVEX.256.F2.0F.W1 E6 /r(dst, src1) \
        | EVEX.512.F2.0F.W1 E6 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtpd2dqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
