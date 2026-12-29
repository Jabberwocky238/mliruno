use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_m32",
    asmfmt = "imul $addr:m32",
    mcfmt = "F7 /5(addr) o32",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulM32 {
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
