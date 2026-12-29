use super::*;

/// `vgetexpbf16`（寄存器、寄存器）
#[mlir::op(
    "x86.vgetexpbf16_rr",
    asmfmt = "vgetexpbf16 $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vgetexpbf16 $dst:ymm1 {k1}{z}, $src1:ymm2 \
        | vgetexpbf16 $dst:zmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.MAP6.W0 42 /r(dst, src1) \
        | EVEX.256.MAP6.W0 42 /r(dst, src1) \
        | EVEX.512.MAP6.W0 42 /r(dst, src1)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vgetexpbf16Rr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
