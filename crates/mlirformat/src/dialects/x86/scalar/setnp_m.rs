use super::*;

/// `setnp`（内存）
#[mlir::op(
    "x86.setnp_m",
    asmfmt = "setnp $addr:m8",
    mcfmt = "0F 9B /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetnpM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
