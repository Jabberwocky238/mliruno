use super::*;

/// `fnstsw`（内存）
#[mlir::op(
    "x86.fnstsw_m",
    asmfmt = "fnstsw $addr:m16",
    mcfmt = "DD /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FnstswM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub x87_out: X87,
}
