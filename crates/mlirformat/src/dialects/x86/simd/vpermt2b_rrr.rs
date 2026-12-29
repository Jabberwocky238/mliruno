use super::*;

/// `vpermt2b`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpermt2b_rrr",
    asmfmt = "vpermt2b $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 \
        | vpermt2b $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vpermt2b $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3",
    mcfmt = "EVEX.128.66.0F38.W0(src2) 7D /r({dst, src1}, src3) \
        | EVEX.256.66.0F38.W0(src2) 7D /r({dst, src1}, src3) \
        | EVEX.512.66.0F38.W0(src2) 7D /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vpermt2bRrr {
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
