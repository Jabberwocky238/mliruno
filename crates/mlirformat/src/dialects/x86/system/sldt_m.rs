use super::*;

/// `sldt`（内存）
#[mlir::op(
    "x86.sldt_m",
    asmfmt = "sldt $addr:m16",
    mcfmt = "0F 00 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SldtM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
