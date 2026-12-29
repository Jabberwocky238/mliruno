use super::*;

/// `fistp`（内存）
#[mlir::op(
    "x86.fistp_m",
    asmfmt = "fistp $addr:m16 \
        | fistp $addr:m32 \
        | fistp $addr:m64",
    mcfmt = "DF /3(addr) \
        | DB /3(addr) \
        | DF /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FistpM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
