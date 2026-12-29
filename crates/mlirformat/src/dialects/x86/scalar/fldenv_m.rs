use super::*;

/// `fldenv`（内存）
#[mlir::op(
    "x86.fldenv_m",
    asmfmt = "fldenv $addr:m",
    mcfmt = "D9 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FldenvM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
