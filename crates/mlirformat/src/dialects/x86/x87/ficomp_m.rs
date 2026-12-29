use super::*;

/// `ficomp`（内存）
#[mlir::op(
    "x86.ficomp_m",
    asmfmt = "ficomp $addr:m16 \
        | ficomp $addr:m32",
    mcfmt = "DE /3(addr) \
        | DA /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FicompM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
