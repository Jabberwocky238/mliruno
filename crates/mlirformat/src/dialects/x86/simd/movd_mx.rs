use super::*;

/// `movd`（内存、MMX 寄存器）
#[mlir::op(
    "x86.movd_mx",
    asmfmt = "movd $addr:m32, $src1:mm2",
    mcfmt = "0F 7E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdMx {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
