use super::*;

/// `clrssbsy`（内存）
#[mlir::op(
    "x86.clrssbsy_m",
    asmfmt = "clrssbsy $addr:m32",
    mcfmt = "F3 0F AE /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ClrssbsyM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
