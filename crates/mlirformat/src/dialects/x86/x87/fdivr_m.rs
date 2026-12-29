use super::*;

/// `fdivr`（内存）
#[mlir::op(
    "x86.fdivr_m",
    asmfmt = "fdivr $addr:m32 \
        | fdivr $addr:m64",
    mcfmt = "D8 /7(addr) \
        | DC /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FdivrM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
