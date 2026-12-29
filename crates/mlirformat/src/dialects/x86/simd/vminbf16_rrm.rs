use super::*;

/// `vminbf16`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vminbf16_rrm",
    asmfmt = "vminbf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m16bcst \
        | vminbf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m16bcst \
        | vminbf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.66.MAP5.W0(src1) 5D /r(dst, addr) \
        | EVEX.256.66.MAP5.W0(src1) 5D /r(dst, addr) \
        | EVEX.512.66.MAP5.W0(src1) 5D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vminbf16Rrm {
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
