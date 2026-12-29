use super::*;

/// `fbld`（内存）
#[mlir::op(
    "x86.fbld_m",
    asmfmt = "fbld $addr:m80",
    mcfmt = "DF /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FbldM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
