use super::*;

/// `movss`（内存、寄存器）
#[mlir::op(
    "x86.movss_mr",
    asmfmt = "movss $addr:m32, $src1:xmm2",
    mcfmt = "F3 0F 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovssMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
