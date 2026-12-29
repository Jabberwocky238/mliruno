use super::*;

/// `sgdtd`（内存）
#[mlir::op(
    "x86.sgdtd_m",
    asmfmt = "sgdtd $addr:m",
    mcfmt = "0F 01 /0(addr) o32 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SgdtdM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
