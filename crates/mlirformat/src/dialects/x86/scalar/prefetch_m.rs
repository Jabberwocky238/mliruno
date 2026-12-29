use super::*;

/// `prefetch`（内存）
#[mlir::op(
    "x86.prefetch_m",
    asmfmt = "prefetch $addr:m8",
    mcfmt = "0F 0D /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PrefetchM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
