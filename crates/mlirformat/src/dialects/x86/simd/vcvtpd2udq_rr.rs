use super::*;

/// `vcvtpd2udq`（寄存器、寄存器）
#[mlir::op(
    "x86.vcvtpd2udq_rr",
    asmfmt = "vcvtpd2udq $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vcvtpd2udq $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vcvtpd2udq $dst:ymm1 {k1}{z}, $src1:zmm2 {er}",
    mcfmt = "EVEX.128.0F.W1 79 /r(dst, src1) \
        | EVEX.256.0F.W1 79 /r(dst, src1) \
        | EVEX.512.0F.W1 79 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtpd2udqRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
