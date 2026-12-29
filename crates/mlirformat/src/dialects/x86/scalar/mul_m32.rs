use super::*;

/// `mul`（内存）
#[mlir::op(
    "x86.mul_m32",
    asmfmt = "mul $addr:m32",
    mcfmt = "F7 /4(addr) o32",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulM32 {
    pub eax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
