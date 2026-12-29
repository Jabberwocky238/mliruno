use super::*;

/// `vcvtuqq2ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtuqq2ps_rm",
    asmfmt = "vcvtuqq2ps $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvtuqq2ps $dst:xmm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvtuqq2ps $dst:ymm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.F2.0F.W1 7A /r(dst, addr) \
        | EVEX.256.F2.0F.W1 7A /r(dst, addr) \
        | EVEX.512.F2.0F.W1 7A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtuqq2psRm {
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
