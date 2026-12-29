use super::*;

/// `movntsd`（内存、寄存器）
#[mlir::op(
    "x86.movntsd_mr",
    asmfmt = "movntsd $addr:m64, $src1:xmm2",
    mcfmt = "F2 0F 2B /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntsdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
