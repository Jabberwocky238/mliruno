use super::*;

/// `mul`（内存）
#[mlir::op(
    "x86.mul_evex_m8",
    asmfmt = "{evex} mul $addr:m8",
    mcfmt = "EVEX.128.MAP4.W0 F6 /4(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulEvexM8 {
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
