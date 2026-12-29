use super::*;

/// `mul`（内存）
#[mlir::op(
    "x86.mul_evex_m64",
    asmfmt = "{evex} mul $addr:m64",
    mcfmt = "EVEX.128.MAP4.W1 F7 /4(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MulEvexM64 {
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
