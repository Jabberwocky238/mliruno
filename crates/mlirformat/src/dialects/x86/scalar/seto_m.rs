use super::*;

/// `seto`（内存）
#[mlir::op(
    "x86.seto_m",
    asmfmt = "seto $addr:m8",
    mcfmt = "0F 90 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetoM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
