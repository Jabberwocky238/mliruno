use super::*;

/// `pextrw`（内存、寄存器、立即数）
#[mlir::op(
    "x86.pextrw_mri",
    asmfmt = "pextrw $addr:m16, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 15 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PextrwMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
