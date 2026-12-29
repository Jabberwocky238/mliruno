use super::*;

/// `vcvttps2uqq`（寄存器、内存）
#[mlir::op(
    "x86.vcvttps2uqq_rm",
    asmfmt = "vcvttps2uqq $dst:xmm1 {k1}{z}, $addr:m64/m32bcst \
        | vcvttps2uqq $dst:ymm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvttps2uqq $dst:zmm1 {k1}{z}, $addr:m256/m32bcst",
    mcfmt = "EVEX.128.66.0F.W0 78 /r(dst, addr) \
        | EVEX.256.66.0F.W0 78 /r(dst, addr) \
        | EVEX.512.66.0F.W0 78 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2uqqRm {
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
