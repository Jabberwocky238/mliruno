use super::*;

/// `mul`（内存）
#[mlir::op(
    "x86.mul_evex_m16",
    asmfmt = "{evex} mul $addr:m16",
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /4(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulEvexM16 {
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
