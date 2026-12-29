use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_evex_m64",
    asmfmt = "{evex} imul $addr:m64",
    mcfmt = "EVEX.128.MAP4.W1 F7 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulEvexM64 {
    pub rax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
