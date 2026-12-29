use super::*;

/// `movhps`（内存、寄存器）
#[mlir::op(
    "x86.movhps_mr",
    asmfmt = "movhps $addr:m64, $src1:xmm2",
    mcfmt = "0F 17 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovhpsMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
