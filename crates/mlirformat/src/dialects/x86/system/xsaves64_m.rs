use super::*;

/// `xsaves64`（内存）
#[mlir::op(
    "x86.xsaves64_m",
    asmfmt = "xsaves64 $addr:m",
    mcfmt = "REX.W 0F C7 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Xsaves64M {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
