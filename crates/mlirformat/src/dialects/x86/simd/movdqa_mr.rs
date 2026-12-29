use super::*;

/// `movdqa`（内存、寄存器）
#[mlir::op(
    "x86.movdqa_mr",
    asmfmt = "movdqa $addr:m128, $src1:xmm2",
    mcfmt = "66 0F 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdqaMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
