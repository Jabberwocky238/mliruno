use super::*;

/// `movups`（内存、寄存器）
#[mlir::op(
    "x86.movups_mr",
    asmfmt = "movups $addr:m128, $src1:xmm2",
    mcfmt = "0F 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovupsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
