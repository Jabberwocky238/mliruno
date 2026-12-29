use super::*;

/// `movaps`（内存、寄存器）
#[mlir::op(
    "x86.movaps_mr",
    asmfmt = "movaps $addr:m128, $src1:xmm2",
    mcfmt = "0F 29 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovapsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
