use super::*;

/// `mov`（内存、段寄存器）
#[mlir::op(
    "x86.mov_my",
    asmfmt = "mov $addr:m16, $sreg:sreg",
    mcfmt = "8C /r(sreg, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovMy {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub sreg: u8,
}
