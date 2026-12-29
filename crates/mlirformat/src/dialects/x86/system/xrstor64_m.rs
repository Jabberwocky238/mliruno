use super::*;

/// `xrstor64`（内存）
#[mlir::op(
    "x86.xrstor64_m",
    asmfmt = "xrstor64 $addr:m",
    mcfmt = "REX.W 0F AE /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Xrstor64M {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
