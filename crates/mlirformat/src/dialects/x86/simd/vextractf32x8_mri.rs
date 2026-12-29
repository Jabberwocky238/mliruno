use super::*;

/// `vextractf32x8`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vextractf32x8_mri",
    asmfmt = "vextractf32x8 $addr:m256 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.512.66.0F3A.W0 1B /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextractf32x8Mri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
