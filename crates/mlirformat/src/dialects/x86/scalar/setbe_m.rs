use super::*;

/// `setbe`（内存）
#[mlir::op(
    "x86.setbe_m",
    asmfmt = "setbe $addr:m8",
    mcfmt = "0F 96 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetbeM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
