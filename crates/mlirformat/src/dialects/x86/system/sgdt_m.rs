use super::*;

/// `sgdt`（内存）
#[mlir::op(
    "x86.sgdt_m",
    asmfmt = "sgdt $addr:m",
    mcfmt = "0F 01 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SgdtM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
