use super::*;

/// `fldcw`（内存）
#[mlir::op(
    "x86.fldcw_m",
    asmfmt = "fldcw $addr:m16",
    mcfmt = "D9 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FldcwM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
