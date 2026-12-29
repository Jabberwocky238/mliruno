use super::*;

/// `movntss`（内存、寄存器）
#[mlir::op(
    "x86.movntss_mr",
    asmfmt = "movntss $addr:m32, $src1:xmm2",
    mcfmt = "F3 0F 2B /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntssMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
