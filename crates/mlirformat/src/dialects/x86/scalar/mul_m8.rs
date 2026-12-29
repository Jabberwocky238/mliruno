use super::*;

/// `mul`（内存）
#[mlir::op(
    "x86.mul_m8",
    asmfmt = "mul $addr:m8",
    mcfmt = "F6 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulM8 {
    pub al: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
