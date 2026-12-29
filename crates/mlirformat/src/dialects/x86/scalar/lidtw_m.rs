use super::*;

/// `lidtw`（内存）
#[mlir::op(
    "x86.lidtw_m",
    asmfmt = "lidtw $addr:m",
    mcfmt = "66 0F 01 /3(addr) o16 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LidtwM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
