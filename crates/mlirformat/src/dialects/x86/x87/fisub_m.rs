use super::*;

/// `fisub`（内存）
#[mlir::op(
    "x86.fisub_m",
    asmfmt = "fisub $addr:m16 \
        | fisub $addr:m32",
    mcfmt = "DE /4(addr) \
        | DA /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FisubM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
