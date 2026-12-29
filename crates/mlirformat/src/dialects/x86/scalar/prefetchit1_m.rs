use super::*;

/// `prefetchit1`（内存）
#[mlir::op(
    "x86.prefetchit1_m",
    asmfmt = "prefetchit1 $addr:m8",
    mcfmt = "0F 18 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Prefetchit1M {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
