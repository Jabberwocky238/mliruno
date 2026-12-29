use super::*;

/// `vbmacxor16x16x16`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vbmacxor16x16x16_rrm",
    asmfmt = "vbmacxor16x16x16 $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m16bcst \
        | vbmacxor16x16x16 $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m16bcst",
    mcfmt = "EVEX.256.MAP6.W1(src2) 80 /r({dst, src1}, addr) \
        | EVEX.512.MAP6.W1(src2) 80 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbmacxor16x16x16Rrm {
    pub src1: ValueId,
    pub src2: ValueId,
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
