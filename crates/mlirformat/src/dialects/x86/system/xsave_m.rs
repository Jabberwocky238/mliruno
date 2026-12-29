use super::*;

/// `xsave`（内存）
#[mlir::op(
    "x86.xsave_m",
    asmfmt = "xsave $addr:m",
    mcfmt = "0F AE /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XsaveM {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
