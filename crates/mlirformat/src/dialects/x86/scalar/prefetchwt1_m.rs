use super::*;

/// `prefetchwt1`（内存）
#[mlir::op(
    "x86.prefetchwt1_m",
    asmfmt = "prefetchwt1 $addr:m8",
    mcfmt = "0F 0D /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Prefetchwt1M {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
