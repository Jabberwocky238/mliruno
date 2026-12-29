use super::*;

/// `movntpd`（内存、寄存器）
#[mlir::op(
    "x86.movntpd_mr",
    asmfmt = "movntpd $addr:m128, $src1:xmm2",
    mcfmt = "66 0F 2B /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntpdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
