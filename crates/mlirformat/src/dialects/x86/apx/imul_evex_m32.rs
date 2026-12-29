use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_evex_m32",
    asmfmt = "{evex} imul $addr:m32",
    mcfmt = "EVEX.128.MAP4.W0 F7 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulEvexM32 {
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
