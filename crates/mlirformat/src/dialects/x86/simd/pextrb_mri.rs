use super::*;

/// `pextrb`（内存、寄存器、立即数）
#[mlir::op(
    "x86.pextrb_mri",
    asmfmt = "pextrb $addr:m8, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 14 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PextrbMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
