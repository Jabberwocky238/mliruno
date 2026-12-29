use super::*;

/// `fisubr`（内存）
#[mlir::op(
    "x86.fisubr_m",
    asmfmt = "fisubr $addr:m16 \
        | fisubr $addr:m32",
    mcfmt = "DE /5(addr) \
        | DA /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FisubrM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
