use super::*;

/// `fidivr`（内存）
#[mlir::op(
    "x86.fidivr_m",
    asmfmt = "fidivr $addr:m16 \
        | fidivr $addr:m32",
    mcfmt = "DE /7(addr) \
        | DA /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FidivrM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
