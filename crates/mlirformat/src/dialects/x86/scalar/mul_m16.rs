use super::*;

/// `mul`（内存）
#[mlir::op(
    "x86.mul_m16",
    asmfmt = "mul $addr:m16",
    mcfmt = "66 F7 /4(addr) o16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulM16 {
    pub ax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
