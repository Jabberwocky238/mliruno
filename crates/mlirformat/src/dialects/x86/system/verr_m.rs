use super::*;

/// `verr`（内存）
#[mlir::op(
    "x86.verr_m",
    asmfmt = "verr $addr:m16",
    mcfmt = "0F 00 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VerrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
