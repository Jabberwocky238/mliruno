use super::*;

/// `lcall`（内存）
#[mlir::op(
    "x86.lcall_m32",
    asmfmt = "lcall $addr:m \
        | lcall $addr:m",
    mcfmt = "66 FF /3(addr) o16 \
        | FF /3(addr) o32",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LcallM32 {
    pub esp: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
