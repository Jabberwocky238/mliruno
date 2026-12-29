use super::*;

/// `fcom`（内存）
#[mlir::op(
    "x86.fcom_m",
    asmfmt = "fcom $addr:m32 \
        | fcom $addr:m64",
    mcfmt = "D8 /2(addr) \
        | DC /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FcomM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
