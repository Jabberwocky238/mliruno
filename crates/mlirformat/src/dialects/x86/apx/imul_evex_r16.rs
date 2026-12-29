use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_evex_r16",
    asmfmt = "{evex} imul $src1:r16",
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /5(src1)"
)]
#[derive(PartialEq)]
pub struct ImulEvexR16 {
    pub src1: ValueId,
    pub ax: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
