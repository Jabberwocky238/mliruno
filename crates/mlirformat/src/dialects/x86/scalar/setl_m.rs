use super::*;

/// `setl`（内存）
#[mlir::op(
    "x86.setl_m",
    asmfmt = "setl $addr:m8",
    mcfmt = "0F 9C /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetlM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
