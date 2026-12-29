use super::*;

/// `movapd`（内存、寄存器）
#[mlir::op(
    "x86.movapd_mr",
    asmfmt = "movapd $addr:m128, $src1:xmm2",
    mcfmt = "66 0F 29 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovapdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
