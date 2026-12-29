use super::*;

/// `vcvtps2iubs`（寄存器、内存）
#[mlir::op(
    "x86.vcvtps2iubs_rm",
    asmfmt = "vcvtps2iubs $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtps2iubs $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvtps2iubs $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.66.MAP5.W0 6B /r(dst, addr) \
        | EVEX.256.66.MAP5.W0 6B /r(dst, addr) \
        | EVEX.512.66.MAP5.W0 6B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2iubsRm {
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
