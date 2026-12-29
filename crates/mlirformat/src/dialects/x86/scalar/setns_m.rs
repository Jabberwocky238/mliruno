use super::*;

/// `setns`（内存）
#[mlir::op(
    "x86.setns_m",
    asmfmt = "setns $addr:m8",
    mcfmt = "0F 99 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetnsM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
