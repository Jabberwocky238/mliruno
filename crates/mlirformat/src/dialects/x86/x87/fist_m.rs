use super::*;

/// `fist`（内存）
#[mlir::op(
    "x86.fist_m",
    asmfmt = "fist $addr:m16 \
        | fist $addr:m32",
    mcfmt = "DF /2(addr) \
        | DB /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FistM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
