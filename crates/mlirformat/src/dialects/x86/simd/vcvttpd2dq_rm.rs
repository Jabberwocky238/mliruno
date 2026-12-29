use super::*;

/// `vcvttpd2dq`（寄存器、内存）
#[mlir::op(
    "x86.vcvttpd2dq_rm",
    asmfmt = "vcvttpd2dq $dst:xmm1, $addr:m128 \
        | vcvttpd2dq $dst:xmm1, $addr:m256 \
        | vcvttpd2dq $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvttpd2dq $dst:xmm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvttpd2dq $dst:ymm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "VEX.128.66.0F.WIG E6 /r(dst, addr) \
        | VEX.256.66.0F.WIG E6 /r(dst, addr) \
        | EVEX.128.66.0F.W1 E6 /r(dst, addr) \
        | EVEX.256.66.0F.W1 E6 /r(dst, addr) \
        | EVEX.512.66.0F.W1 E6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttpd2dqRm {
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
