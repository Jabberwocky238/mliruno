use super::*;

/// `vextractf64x4`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vextractf64x4_rri",
    asmfmt = "vextractf64x4 $dst:ymm1 {k1}{z}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.512.66.0F3A.W1 1B /r(src1, dst) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextractf64x4Rri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
