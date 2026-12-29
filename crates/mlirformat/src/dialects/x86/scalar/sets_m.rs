use super::*;

/// `sets`（内存）
#[mlir::op(
    "x86.sets_m",
    asmfmt = "sets $addr:m8",
    mcfmt = "0F 98 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetsM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
