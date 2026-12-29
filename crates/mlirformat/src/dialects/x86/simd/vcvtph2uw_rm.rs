use super::*;

/// `vcvtph2uw`（寄存器、内存）
#[mlir::op(
    "x86.vcvtph2uw_rm",
    asmfmt = "vcvtph2uw $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvtph2uw $dst:ymm1 {k1}{z}, $addr:m256/m16bcst \
        | vcvtph2uw $dst:zmm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.MAP5.W0 7D /r(dst, addr) \
        | EVEX.256.MAP5.W0 7D /r(dst, addr) \
        | EVEX.512.MAP5.W0 7D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2uwRm {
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
