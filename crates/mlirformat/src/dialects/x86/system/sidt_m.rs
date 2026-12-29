use super::*;

/// `sidt`（内存）
#[mlir::op(
    "x86.sidt_m",
    asmfmt = "sidt $addr:m",
    mcfmt = "0F 01 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SidtM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
