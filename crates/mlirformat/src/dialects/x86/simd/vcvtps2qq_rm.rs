use super::*;

/// `vcvtps2qq`（寄存器、内存）
#[mlir::op(
    "x86.vcvtps2qq_rm",
    asmfmt = "vcvtps2qq $dst:xmm1 {k1}{z}, $addr:m64/m32bcst \
        | vcvtps2qq $dst:ymm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtps2qq $dst:zmm1 {k1}{z}, $addr:m256/m32bcst",
    mcfmt = "EVEX.128.66.0F.W0 7B /r(dst, addr) \
        | EVEX.256.66.0F.W0 7B /r(dst, addr) \
        | EVEX.512.66.0F.W0 7B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2qqRm {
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
