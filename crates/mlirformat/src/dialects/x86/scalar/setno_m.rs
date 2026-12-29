use super::*;

/// `setno`（内存）
#[mlir::op(
    "x86.setno_m",
    asmfmt = "setno $addr:m8",
    mcfmt = "0F 91 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetnoM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
