use super::*;

/// `clflush`（内存）
#[mlir::op(
    "x86.clflush_m",
    asmfmt = "clflush $addr:m8",
    mcfmt = "0F AE /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ClflushM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
