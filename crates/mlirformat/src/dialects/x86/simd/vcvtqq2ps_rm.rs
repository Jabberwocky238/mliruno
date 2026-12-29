use super::*;

/// `vcvtqq2ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtqq2ps_rm",
    asmfmt = "vcvtqq2ps $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvtqq2ps $dst:xmm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvtqq2ps $dst:ymm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.0F.W1 5B /r(dst, addr) \
        | EVEX.256.0F.W1 5B /r(dst, addr) \
        | EVEX.512.0F.W1 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtqq2psRm {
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
