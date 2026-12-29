use super::*;

/// `movntps`（内存、寄存器）
#[mlir::op(
    "x86.movntps_mr",
    asmfmt = "movntps $addr:m128, $src1:xmm2",
    mcfmt = "0F 2B /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntpsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
