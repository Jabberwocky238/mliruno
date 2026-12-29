use super::*;

/// `frstor`（内存）
#[mlir::op(
    "x86.frstor_m",
    asmfmt = "frstor $addr:m",
    mcfmt = "DD /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FrstorM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
