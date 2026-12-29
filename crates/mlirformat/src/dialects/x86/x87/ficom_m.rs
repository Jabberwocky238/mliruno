use super::*;

/// `ficom`（内存）
#[mlir::op(
    "x86.ficom_m",
    asmfmt = "ficom $addr:m16 \
        | ficom $addr:m32",
    mcfmt = "DE /2(addr) \
        | DA /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FicomM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
