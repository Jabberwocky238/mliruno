use super::*;

/// `movlpd`（内存、寄存器）
#[mlir::op(
    "x86.movlpd_mr",
    asmfmt = "movlpd $addr:m64, $src1:xmm2",
    mcfmt = "66 0F 13 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovlpdMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
