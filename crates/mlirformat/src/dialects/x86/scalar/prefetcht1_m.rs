use super::*;

/// `prefetcht1`（内存）
#[mlir::op(
    "x86.prefetcht1_m",
    asmfmt = "prefetcht1 $addr:m8",
    mcfmt = "0F 18 /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Prefetcht1M {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
