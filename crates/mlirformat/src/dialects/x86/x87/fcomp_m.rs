use super::*;

/// `fcomp`（内存）
#[mlir::op(
    "x86.fcomp_m",
    asmfmt = "fcomp $addr:m32 \
        | fcomp $addr:m64",
    mcfmt = "D8 /3(addr) \
        | DC /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FcompM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
