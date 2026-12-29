use super::*;

/// `fdiv`（内存）
#[mlir::op(
    "x86.fdiv_m",
    asmfmt = "fdiv $addr:m32 \
        | fdiv $addr:m64",
    mcfmt = "D8 /6(addr) \
        | DC /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FdivM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
