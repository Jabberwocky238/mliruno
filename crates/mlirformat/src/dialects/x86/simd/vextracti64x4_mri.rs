use super::*;

/// `vextracti64x4`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vextracti64x4_mri",
    asmfmt = "vextracti64x4 $addr:m256 {k1}, $src1:zmm2, $imm:imm8",
    mcfmt = "EVEX.512.66.0F3A.W1 3B /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextracti64x4Mri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
