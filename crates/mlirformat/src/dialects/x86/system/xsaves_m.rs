use super::*;

/// `xsaves`（内存）
#[mlir::op(
    "x86.xsaves_m",
    asmfmt = "xsaves $addr:m",
    mcfmt = "0F C7 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XsavesM {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
