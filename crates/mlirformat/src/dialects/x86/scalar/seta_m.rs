use super::*;

/// `seta`（内存）
#[mlir::op(
    "x86.seta_m",
    asmfmt = "seta $addr:m8",
    mcfmt = "0F 97 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetaM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
