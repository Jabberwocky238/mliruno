use super::*;

/// `clwb`（内存）
#[mlir::op(
    "x86.clwb_m",
    asmfmt = "clwb $addr:m8",
    mcfmt = "66 0F AE /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ClwbM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
