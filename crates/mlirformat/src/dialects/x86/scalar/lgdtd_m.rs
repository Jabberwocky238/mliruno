use super::*;

/// `lgdtd`（内存）
#[mlir::op(
    "x86.lgdtd_m",
    asmfmt = "lgdtd $addr:m",
    mcfmt = "0F 01 /2(addr) o32 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LgdtdM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
