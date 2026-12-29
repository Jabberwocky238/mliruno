use super::*;

/// `fmul`（内存）
#[mlir::op(
    "x86.fmul_m",
    asmfmt = "fmul $addr:m32 \
        | fmul $addr:m64",
    mcfmt = "D8 /1(addr) \
        | DC /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FmulM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
