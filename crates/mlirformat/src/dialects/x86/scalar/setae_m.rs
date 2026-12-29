use super::*;

/// `setae`（内存）
#[mlir::op(
    "x86.setae_m",
    asmfmt = "setae $addr:m8",
    mcfmt = "0F 93 /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetaeM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
}
