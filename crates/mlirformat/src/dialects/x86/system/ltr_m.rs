use super::*;

/// `ltr`（内存）
#[mlir::op(
    "x86.ltr_m",
    asmfmt = "ltr $addr:m16",
    mcfmt = "0F 00 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LtrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
