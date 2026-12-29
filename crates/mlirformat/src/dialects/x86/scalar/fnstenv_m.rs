use super::*;

/// `fnstenv`（内存）
#[mlir::op(
    "x86.fnstenv_m",
    asmfmt = "fnstenv $addr:m",
    mcfmt = "D9 /6(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FnstenvM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
