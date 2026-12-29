use super::*;

/// `vcvttps2udq`（寄存器、内存）
#[mlir::op(
    "x86.vcvttps2udq_rm",
    asmfmt = "vcvttps2udq $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvttps2udq $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvttps2udq $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.0F.W0 78 /r(dst, addr) \
        | EVEX.256.0F.W0 78 /r(dst, addr) \
        | EVEX.512.0F.W0 78 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2udqRm {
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
