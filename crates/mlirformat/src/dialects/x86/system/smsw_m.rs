use super::*;

/// `smsw`（内存）
#[mlir::op(
    "x86.smsw_m",
    asmfmt = "smsw $addr:m16",
    mcfmt = "0F 01 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SmswM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
