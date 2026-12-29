use super::*;

/// `vbmacxor16x16x16`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vbmacxor16x16x16_rrr",
    asmfmt = "vbmacxor16x16x16 $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vbmacxor16x16x16 $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3",
    mcfmt = "EVEX.256.MAP6.W1(src2) 80 /r({dst, src1}, src3) \
        | EVEX.512.MAP6.W1(src2) 80 /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbmacxor16x16x16Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
