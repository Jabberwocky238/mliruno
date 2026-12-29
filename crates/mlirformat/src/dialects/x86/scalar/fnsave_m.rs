use super::*;

/// `fnsave`（内存）
#[mlir::op(
    "x86.fnsave_m",
    asmfmt = "fnsave $addr:m",
    mcfmt = "DD /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FnsaveM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
