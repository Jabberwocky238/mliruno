use super::*;

/// `lldt`（内存）
#[mlir::op(
    "x86.lldt_m",
    asmfmt = "lldt $addr:m16",
    mcfmt = "0F 00 /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LldtM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
