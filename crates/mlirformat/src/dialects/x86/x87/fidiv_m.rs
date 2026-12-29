use super::*;

/// `fidiv`（内存）
#[mlir::op(
    "x86.fidiv_m",
    asmfmt = "fidiv $addr:m16 \
        | fidiv $addr:m32",
    mcfmt = "DE /6(addr) \
        | DA /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FidivM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
