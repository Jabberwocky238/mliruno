use super::*;

/// `prefetchit0`（内存）
#[mlir::op(
    "x86.prefetchit0_m",
    asmfmt = "prefetchit0 $addr:m8",
    mcfmt = "0F 18 /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Prefetchit0M {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
