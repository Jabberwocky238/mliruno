use super::*;

/// `setne`（内存）
#[mlir::op(
    "x86.setne_m",
    asmfmt = "setne $addr:m8",
    mcfmt = "0F 95 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetneM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
