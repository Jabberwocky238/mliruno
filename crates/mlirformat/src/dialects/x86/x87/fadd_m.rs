use super::*;

/// `fadd`（内存）
#[mlir::op(
    "x86.fadd_m",
    asmfmt = "fadd $addr:m32 \
        | fadd $addr:m64",
    mcfmt = "D8 /0(addr) \
        | DC /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FaddM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
