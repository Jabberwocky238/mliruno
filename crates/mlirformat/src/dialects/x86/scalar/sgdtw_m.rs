use super::*;

/// `sgdtw`（内存）
#[mlir::op(
    "x86.sgdtw_m",
    asmfmt = "sgdtw $addr:m",
    mcfmt = "66 0F 01 /0(addr) o16 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SgdtwM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
