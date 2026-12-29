use super::*;

/// `nop`（内存）
#[mlir::op(
    "x86.nop_m",
    asmfmt = "nop $addr:m32 \
        | nop $addr:m64 \
        | nop $addr:m16",
    mcfmt = "0F 1F /0(addr) o32 \
        | REX.W 0F 1F /0(addr) \
        | 66 0F 1F /0(addr) o16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NopM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
