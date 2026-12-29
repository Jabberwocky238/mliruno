use super::*;

/// `setge`（内存）
#[mlir::op(
    "x86.setge_m",
    asmfmt = "setge $addr:m8",
    mcfmt = "0F 9D /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetgeM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
