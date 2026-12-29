use super::*;

/// `lgdt`（内存）
#[mlir::op(
    "x86.lgdt_m",
    asmfmt = "lgdt $addr:m",
    mcfmt = "0F 01 /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LgdtM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
