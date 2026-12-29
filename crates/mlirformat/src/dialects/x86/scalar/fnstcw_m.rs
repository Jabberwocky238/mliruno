use super::*;

/// `fnstcw`（内存）
#[mlir::op(
    "x86.fnstcw_m",
    asmfmt = "fnstcw $addr:m16",
    mcfmt = "D9 /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FnstcwM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
