use super::*;

/// `fimul`（内存）
#[mlir::op(
    "x86.fimul_m",
    asmfmt = "fimul $addr:m16 \
        | fimul $addr:m32",
    mcfmt = "DE /1(addr) \
        | DA /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FimulM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
