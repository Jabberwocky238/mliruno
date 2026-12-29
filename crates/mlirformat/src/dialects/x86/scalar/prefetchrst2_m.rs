use super::*;

/// `prefetchrst2`（内存）
#[mlir::op(
    "x86.prefetchrst2_m",
    asmfmt = "prefetchrst2 $addr:m8",
    mcfmt = "0F 18 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Prefetchrst2M {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
