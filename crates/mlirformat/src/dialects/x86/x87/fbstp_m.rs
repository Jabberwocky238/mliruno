use super::*;

/// `fbstp`（内存）
#[mlir::op(
    "x86.fbstp_m",
    asmfmt = "fbstp $addr:m80",
    mcfmt = "DF /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FbstpM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
