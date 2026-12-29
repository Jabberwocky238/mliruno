use super::*;

/// `xrstor`（内存）
#[mlir::op(
    "x86.xrstor_m",
    asmfmt = "xrstor $addr:m",
    mcfmt = "0F AE /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XrstorM {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
