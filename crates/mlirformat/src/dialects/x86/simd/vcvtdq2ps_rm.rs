use super::*;

/// `vcvtdq2ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtdq2ps_rm",
    asmfmt = "vcvtdq2ps $dst:xmm1, $addr:m128 \
        | vcvtdq2ps $dst:ymm1, $addr:m256 \
        | vcvtdq2ps $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtdq2ps $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvtdq2ps $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "VEX.128.0F.WIG 5B /r(dst, addr) \
        | VEX.256.0F.WIG 5B /r(dst, addr) \
        | EVEX.128.0F.W0 5B /r(dst, addr) \
        | EVEX.256.0F.W0 5B /r(dst, addr) \
        | EVEX.512.0F.W0 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtdq2psRm {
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
