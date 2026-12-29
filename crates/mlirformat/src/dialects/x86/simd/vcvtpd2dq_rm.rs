use super::*;

/// `vcvtpd2dq`（寄存器、内存）
#[mlir::op(
    "x86.vcvtpd2dq_rm",
    asmfmt = "vcvtpd2dq $dst:xmm1, $addr:m128 \
        | vcvtpd2dq $dst:xmm1, $addr:m256 \
        | vcvtpd2dq $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvtpd2dq $dst:xmm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvtpd2dq $dst:ymm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "VEX.128.F2.0F.WIG E6 /r(dst, addr) \
        | VEX.256.F2.0F.WIG E6 /r(dst, addr) \
        | EVEX.128.F2.0F.W1 E6 /r(dst, addr) \
        | EVEX.256.F2.0F.W1 E6 /r(dst, addr) \
        | EVEX.512.F2.0F.W1 E6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtpd2dqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
