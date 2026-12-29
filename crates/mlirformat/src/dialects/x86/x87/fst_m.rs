use super::*;

/// `fst`（内存）
#[mlir::op(
    "x86.fst_m",
    asmfmt = "fst $addr:m32 \
        | fst $addr:m64",
    mcfmt = "D9 /2(addr) \
        | DD /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FstM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
