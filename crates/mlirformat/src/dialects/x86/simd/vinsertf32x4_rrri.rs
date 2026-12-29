use super::*;

/// `vinsertf32x4`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vinsertf32x4_rrri",
    asmfmt = "vinsertf32x4 $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:xmm3, $imm:imm8 \
        | vinsertf32x4 $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:xmm3, $imm:imm8",
    mcfmt = "EVEX.256.66.0F3A.W0(src1) 18 /r(dst, src2) ib(imm) \
        | EVEX.512.66.0F3A.W0(src1) 18 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vinsertf32x4Rrri {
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
