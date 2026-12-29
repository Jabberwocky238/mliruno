use super::*;

/// `movupd`（内存、寄存器）
#[mlir::op(
    "x86.movupd_mr",
    asmfmt = "movupd $addr:m128, $src1:xmm2",
    mcfmt = "66 0F 11 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovupdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
