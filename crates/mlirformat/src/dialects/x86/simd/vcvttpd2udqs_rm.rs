use super::*;

/// `vcvttpd2udqs`（寄存器、内存）
#[mlir::op(
    "x86.vcvttpd2udqs_rm",
    asmfmt = "vcvttpd2udqs $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvttpd2udqs $dst:xmm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvttpd2udqs $dst:ymm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.MAP5.W1 6C /r(dst, addr) \
        | EVEX.256.MAP5.W1 6C /r(dst, addr) \
        | EVEX.512.MAP5.W1 6C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttpd2udqsRm {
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
