use super::*;

/// `xsavec64`（内存）
#[mlir::op(
    "x86.xsavec64_m",
    asmfmt = "xsavec64 $addr:m",
    mcfmt = "REX.W 0F C7 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Xsavec64M {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
