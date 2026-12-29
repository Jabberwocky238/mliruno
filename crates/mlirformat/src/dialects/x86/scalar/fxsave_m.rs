use super::*;

/// `fxsave`（内存）
#[mlir::op(
    "x86.fxsave_m",
    asmfmt = "fxsave $addr:m",
    mcfmt = "0F AE /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FxsaveM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
