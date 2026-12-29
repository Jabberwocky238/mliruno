use super::*;

/// `vcvttps2uqqs`（寄存器、内存）
#[mlir::op(
    "x86.vcvttps2uqqs_rm",
    asmfmt = "vcvttps2uqqs $dst:xmm1 {k1}{z}, $addr:m64/m32bcst \
        | vcvttps2uqqs $dst:ymm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvttps2uqqs $dst:zmm1 {k1}{z}, $addr:m256/m32bcst",
    mcfmt = "EVEX.128.66.MAP5.W0 6C /r(dst, addr) \
        | EVEX.256.66.MAP5.W0 6C /r(dst, addr) \
        | EVEX.512.66.MAP5.W0 6C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2uqqsRm {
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
