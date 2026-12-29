use super::*;

/// `mov`（段寄存器、内存）
#[mlir::op(
    "x86.mov_ym",
    asmfmt = "mov $sreg:sreg, $addr:m16",
    mcfmt = "8E /r(sreg, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovYm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub sreg: u8,
}
