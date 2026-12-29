use super::*;

/// `fxrstor64`（内存）
#[mlir::op(
    "x86.fxrstor64_m",
    asmfmt = "fxrstor64 $addr:m",
    mcfmt = "REX.W 0F AE /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Fxrstor64M {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
