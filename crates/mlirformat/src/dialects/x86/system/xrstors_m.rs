use super::*;

/// `xrstors`（内存）
#[mlir::op(
    "x86.xrstors_m",
    asmfmt = "xrstors $addr:m",
    mcfmt = "0F C7 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XrstorsM {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
