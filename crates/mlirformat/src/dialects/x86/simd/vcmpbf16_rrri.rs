use super::*;

/// `vcmpbf16`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vcmpbf16_rrri",
    asmfmt = "vcmpbf16 $dst:k1 {k1}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vcmpbf16 $dst:k1 {k1}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vcmpbf16 $dst:k1 {k1}, $src1:zmm2, $src2:zmm3, $imm:imm8",
    mcfmt = "EVEX.128.F2.0F3A.W0(src1) C2 /r(dst, src2) ib(imm) \
        | EVEX.256.F2.0F3A.W0(src1) C2 /r(dst, src2) ib(imm) \
        | EVEX.512.F2.0F3A.W0(src1) C2 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcmpbf16Rrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
