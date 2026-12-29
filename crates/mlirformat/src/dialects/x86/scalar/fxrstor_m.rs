use super::*;

/// `fxrstor`（内存）
#[mlir::op(
    "x86.fxrstor_m",
    asmfmt = "fxrstor $addr:m",
    mcfmt = "0F AE /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FxrstorM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
