use super::*;

/// `vaddbf16`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vaddbf16_rrm",
    asmfmt = "vaddbf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m16bcst \
        | vaddbf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m16bcst \
        | vaddbf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.66.MAP5.W0(src1) 58 /r(dst, addr) \
        | EVEX.256.66.MAP5.W0(src1) 58 /r(dst, addr) \
        | EVEX.512.66.MAP5.W0(src1) 58 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vaddbf16Rrm {
    pub src1: ValueId,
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
