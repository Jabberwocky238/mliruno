use super::*;

/// `fxsave64`（内存）
#[mlir::op(
    "x86.fxsave64_m",
    asmfmt = "fxsave64 $addr:m",
    mcfmt = "REX.W 0F AE /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Fxsave64M {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
