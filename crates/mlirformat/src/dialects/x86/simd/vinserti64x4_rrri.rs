use super::*;

/// `vinserti64x4`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vinserti64x4_rrri",
    asmfmt = "vinserti64x4 $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:ymm3, $imm:imm8",
    mcfmt = "EVEX.512.66.0F3A.W1(src1) 3A /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vinserti64x4Rrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
