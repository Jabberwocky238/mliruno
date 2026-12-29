use super::*;

/// `prefetcht0`（内存）
#[mlir::op(
    "x86.prefetcht0_m",
    asmfmt = "prefetcht0 $addr:m8",
    mcfmt = "0F 18 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Prefetcht0M {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
