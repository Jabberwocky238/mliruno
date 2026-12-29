use super::*;

/// `lidt`（内存）
#[mlir::op(
    "x86.lidt_m",
    asmfmt = "lidt $addr:m",
    mcfmt = "0F 01 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LidtM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
