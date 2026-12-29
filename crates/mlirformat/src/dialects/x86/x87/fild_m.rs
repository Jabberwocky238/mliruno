use super::*;

/// `fild`（内存）
#[mlir::op(
    "x86.fild_m",
    asmfmt = "fild $addr:m16 \
        | fild $addr:m32 \
        | fild $addr:m64",
    mcfmt = "DF /0(addr) \
        | DB /0(addr) \
        | DF /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FildM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
