use super::*;

/// `fsub`（内存）
#[mlir::op(
    "x86.fsub_m",
    asmfmt = "fsub $addr:m32 \
        | fsub $addr:m64",
    mcfmt = "D8 /4(addr) \
        | DC /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FsubM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
