use super::*;

/// `xrstors64`（内存）
#[mlir::op(
    "x86.xrstors64_m",
    asmfmt = "xrstors64 $addr:m",
    mcfmt = "REX.W 0F C7 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Xrstors64M {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
