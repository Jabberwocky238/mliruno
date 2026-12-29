use super::*;

/// `lgdtw`（内存）
#[mlir::op(
    "x86.lgdtw_m",
    asmfmt = "lgdtw $addr:m",
    mcfmt = "66 0F 01 /2(addr) o16 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LgdtwM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
