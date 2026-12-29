use super::*;

/// `prefetchw`（内存）
#[mlir::op(
    "x86.prefetchw_m",
    asmfmt = "prefetchw $addr:m8",
    mcfmt = "0F 0D /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PrefetchwM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
