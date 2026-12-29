use super::*;

/// `vcvttpd2qqs`（寄存器、内存）
#[mlir::op(
    "x86.vcvttpd2qqs_rm",
    asmfmt = "vcvttpd2qqs $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvttpd2qqs $dst:ymm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvttpd2qqs $dst:zmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.66.MAP5.W1 6D /r(dst, addr) \
        | EVEX.256.66.MAP5.W1 6D /r(dst, addr) \
        | EVEX.512.66.MAP5.W1 6D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttpd2qqsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
