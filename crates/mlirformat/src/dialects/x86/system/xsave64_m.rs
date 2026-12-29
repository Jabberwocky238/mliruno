use super::*;

/// `xsave64`（内存）
#[mlir::op(
    "x86.xsave64_m",
    asmfmt = "xsave64 $addr:m",
    mcfmt = "REX.W 0F AE /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Xsave64M {
    pub edx: ValueId,
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
