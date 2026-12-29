use super::*;

/// `pextrd`（内存、寄存器、立即数）
#[mlir::op(
    "x86.pextrd_mri",
    asmfmt = "pextrd $addr:m32, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 16 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PextrdMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
