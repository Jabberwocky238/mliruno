use super::*;

/// `xsaveopt64`（内存）
#[mlir::op(
    "x86.xsaveopt64_m",
    asmfmt = "xsaveopt64 $addr:m",
    mcfmt = "REX.W 0F AE /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Xsaveopt64M {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
