use super::*;

/// `setb`（内存）
#[mlir::op(
    "x86.setb_m",
    asmfmt = "setb $addr:m8",
    mcfmt = "0F 92 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetbM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
