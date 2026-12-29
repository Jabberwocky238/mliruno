use super::*;

/// `str`（内存）
#[mlir::op(
    "x86.str_m",
    asmfmt = "str $addr:m16",
    mcfmt = "0F 00 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct StrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
