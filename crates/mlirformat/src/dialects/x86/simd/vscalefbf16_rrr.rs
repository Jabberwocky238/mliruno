use super::*;

/// `vscalefbf16`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vscalefbf16_rrr",
    asmfmt = "vscalefbf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vscalefbf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vscalefbf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "EVEX.128.MAP6.W0(src1) 2C /r(dst, src2) \
        | EVEX.256.MAP6.W0(src1) 2C /r(dst, src2) \
        | EVEX.512.MAP6.W0(src1) 2C /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vscalefbf16Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
