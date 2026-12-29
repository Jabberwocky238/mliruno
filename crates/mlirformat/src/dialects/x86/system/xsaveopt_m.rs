use super::*;

/// `xsaveopt`（内存）
#[mlir::op(
    "x86.xsaveopt_m",
    asmfmt = "xsaveopt $addr:m",
    mcfmt = "0F AE /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XsaveoptM {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
