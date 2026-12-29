use super::*;

/// `lmsw`（内存）
#[mlir::op(
    "x86.lmsw_m",
    asmfmt = "lmsw $addr:m16",
    mcfmt = "0F 01 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LmswM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
