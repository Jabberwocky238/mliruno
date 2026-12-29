use super::*;

/// `sidtd`（内存）
#[mlir::op(
    "x86.sidtd_m",
    asmfmt = "sidtd $addr:m",
    mcfmt = "0F 01 /1(addr) o32 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SidtdM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
