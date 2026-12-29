use super::*;

/// `prefetchnta`（内存）
#[mlir::op(
    "x86.prefetchnta_m",
    asmfmt = "prefetchnta $addr:m8",
    mcfmt = "0F 18 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PrefetchntaM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
