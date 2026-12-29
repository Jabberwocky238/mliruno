use super::*;

/// `vinsertf32x8`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vinsertf32x8_rrri",
    asmfmt = "vinsertf32x8 $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:ymm3, $imm:imm8",
    mcfmt = "EVEX.512.66.0F3A.W0(src1) 1A /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vinsertf32x8Rrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
