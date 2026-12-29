use super::*;

/// `sete`（内存）
#[mlir::op(
    "x86.sete_m",
    asmfmt = "sete $addr:m8",
    mcfmt = "0F 94 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SeteM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
