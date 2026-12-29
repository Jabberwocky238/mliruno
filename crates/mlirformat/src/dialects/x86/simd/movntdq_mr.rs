use super::*;

/// `movntdq`（内存、寄存器）
#[mlir::op(
    "x86.movntdq_mr",
    asmfmt = "movntdq $addr:m128, $src1:xmm2",
    mcfmt = "66 0F E7 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovntdqMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
