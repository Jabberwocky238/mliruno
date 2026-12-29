use super::*;

/// `movq`（内存、寄存器）
#[mlir::op(
    "x86.movq_mr",
    asmfmt = "movq $addr:m64, $src1:xmm2",
    mcfmt = "66 0F D6 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
