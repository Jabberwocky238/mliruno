use super::*;

/// `movsd`（内存、寄存器）
#[mlir::op(
    "x86.movsd_mr",
    asmfmt = "movsd $addr:m64, $src1:xmm2",
    mcfmt = "F2 0F 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovsdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
