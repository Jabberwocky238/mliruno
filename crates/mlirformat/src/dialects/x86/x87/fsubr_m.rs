use super::*;

/// `fsubr`（内存）
#[mlir::op(
    "x86.fsubr_m",
    asmfmt = "fsubr $addr:m32 \
        | fsubr $addr:m64",
    mcfmt = "D8 /5(addr) \
        | DC /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FsubrM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
