use super::*;

/// `verw`（内存）
#[mlir::op(
    "x86.verw_m",
    asmfmt = "verw $addr:m16",
    mcfmt = "0F 00 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VerwM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
