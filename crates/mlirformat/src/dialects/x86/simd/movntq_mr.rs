use super::*;

/// `movntq`（内存、寄存器）
#[mlir::op(
    "x86.movntq_mr",
    asmfmt = "movntq $addr:m64, $src1:mm2",
    mcfmt = "0F E7 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
