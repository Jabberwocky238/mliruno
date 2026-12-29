use super::*;

/// `pextrq`（内存、寄存器、立即数）
#[mlir::op(
    "x86.pextrq_mri",
    asmfmt = "pextrq $addr:m64, $src1:xmm2, $imm:imm8",
    mcfmt = "66 REX.W 0F 3A 16 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PextrqMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
