use super::*;

/// `vfnmsub132bf16`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfnmsub132bf16_rrr",
    asmfmt = "vfnmsub132bf16 $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 \
        | vfnmsub132bf16 $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vfnmsub132bf16 $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3",
    mcfmt = "EVEX.128.MAP6.W0(src2) 9E /r({dst, src1}, src3) \
        | EVEX.256.MAP6.W0(src2) 9E /r({dst, src1}, src3) \
        | EVEX.512.MAP6.W0(src2) 9E /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfnmsub132bf16Rrr {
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
