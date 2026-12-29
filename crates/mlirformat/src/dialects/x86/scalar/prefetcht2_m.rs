use super::*;

/// `prefetcht2`（内存）
#[mlir::op(
    "x86.prefetcht2_m",
    asmfmt = "prefetcht2 $addr:m8",
    mcfmt = "0F 18 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Prefetcht2M {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
