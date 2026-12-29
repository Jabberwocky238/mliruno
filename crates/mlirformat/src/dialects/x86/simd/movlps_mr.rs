use super::*;

/// `movlps`（内存、寄存器）
#[mlir::op(
    "x86.movlps_mr",
    asmfmt = "movlps $addr:m64, $src1:xmm2",
    mcfmt = "0F 13 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovlpsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
