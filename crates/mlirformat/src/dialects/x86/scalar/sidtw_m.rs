use super::*;

/// `sidtw`（内存）
#[mlir::op(
    "x86.sidtw_m",
    asmfmt = "sidtw $addr:m",
    mcfmt = "66 0F 01 /1(addr) o16 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SidtwM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
