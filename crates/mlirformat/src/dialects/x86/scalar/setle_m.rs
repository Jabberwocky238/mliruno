use super::*;

/// `setle`（内存）
#[mlir::op(
    "x86.setle_m",
    asmfmt = "setle $addr:m8",
    mcfmt = "0F 9E /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetleM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
