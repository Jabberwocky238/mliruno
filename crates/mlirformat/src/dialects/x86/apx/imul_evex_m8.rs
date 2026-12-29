use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_evex_m8",
    asmfmt = "{evex} imul $addr:m8",
    mcfmt = "EVEX.128.MAP4.W0 F6 /5(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulEvexM8 {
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
