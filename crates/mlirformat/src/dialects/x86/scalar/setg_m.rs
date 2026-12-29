use super::*;

/// `setg`（内存）
#[mlir::op(
    "x86.setg_m",
    asmfmt = "setg $addr:m8",
    mcfmt = "0F 9F /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetgM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
