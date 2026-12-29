use super::*;

/// `lidtd`（内存）
#[mlir::op(
    "x86.lidtd_m",
    asmfmt = "lidtd $addr:m",
    mcfmt = "0F 01 /3(addr) o32 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LidtdM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
