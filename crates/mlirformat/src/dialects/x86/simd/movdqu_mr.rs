use super::*;

/// `movdqu`（内存、寄存器）
#[mlir::op(
    "x86.movdqu_mr",
    asmfmt = "movdqu $addr:m128, $src1:xmm2",
    mcfmt = "F3 0F 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdquMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
