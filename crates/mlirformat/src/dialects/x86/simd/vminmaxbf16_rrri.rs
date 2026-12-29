use super::*;

/// `vminmaxbf16`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vminmaxbf16_rrri",
    asmfmt = "vminmaxbf16 $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vminmaxbf16 $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vminmaxbf16 $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3, $imm:imm8",
    mcfmt = "EVEX.128.F2.0F3A.W0(src1) 52 /r(dst, src2) ib(imm) \
        | EVEX.256.F2.0F3A.W0(src1) 52 /r(dst, src2) ib(imm) \
        | EVEX.512.F2.0F3A.W0(src1) 52 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vminmaxbf16Rrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
