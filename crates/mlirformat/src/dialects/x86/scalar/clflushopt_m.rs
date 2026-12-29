use super::*;

/// `clflushopt`（内存）
#[mlir::op(
    "x86.clflushopt_m",
    asmfmt = "clflushopt $addr:m8",
    mcfmt = "66 0F AE /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ClflushoptM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
