use super::*;

/// `xsavec`（内存）
#[mlir::op(
    "x86.xsavec_m",
    asmfmt = "xsavec $addr:m",
    mcfmt = "0F C7 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XsavecM {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
