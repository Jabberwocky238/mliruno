use super::*;

/// `vcvtph2iubs`（寄存器、内存）
#[mlir::op(
    "x86.vcvtph2iubs_rm",
    asmfmt = "vcvtph2iubs $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvtph2iubs $dst:ymm1 {k1}{z}, $addr:m256/m16bcst \
        | vcvtph2iubs $dst:zmm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.MAP5.W0 6B /r(dst, addr) \
        | EVEX.256.MAP5.W0 6B /r(dst, addr) \
        | EVEX.512.MAP5.W0 6B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2iubsRm {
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
