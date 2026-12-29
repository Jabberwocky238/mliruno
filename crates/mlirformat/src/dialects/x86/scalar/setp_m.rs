use super::*;

/// `setp`（内存）
#[mlir::op(
    "x86.setp_m",
    asmfmt = "setp $addr:m8",
    mcfmt = "0F 9A /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetpM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
