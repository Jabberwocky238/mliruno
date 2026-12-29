use super::*;

/// `arpl`（内存、寄存器）
#[mlir::op(
    "x86.arpl_mr",
    asmfmt = "arpl $addr:m16, $src1:r16",
    mcfmt = "63 /r(src1, addr) N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ArplMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
