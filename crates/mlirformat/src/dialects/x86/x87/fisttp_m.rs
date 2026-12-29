use super::*;

/// `fisttp`（内存）
#[mlir::op(
    "x86.fisttp_m",
    asmfmt = "fisttp $addr:m16 \
        | fisttp $addr:m32 \
        | fisttp $addr:m64",
    mcfmt = "DF /1(addr) \
        | DB /1(addr) \
        | DD /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FisttpM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
