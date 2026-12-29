use super::*;

/// `movq`（内存、MMX 寄存器）
#[mlir::op(
    "x86.movq_mx",
    asmfmt = "movq $addr:m64, $src1:mm2",
    mcfmt = "0F 7F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovqMx {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
