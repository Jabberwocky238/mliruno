use super::*;

/// `fiadd`（内存）
#[mlir::op(
    "x86.fiadd_m",
    asmfmt = "fiadd $addr:m16 \
        | fiadd $addr:m32",
    mcfmt = "DE /0(addr) \
        | DA /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FiaddM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
