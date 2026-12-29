use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_evex_r8",
    asmfmt = "{evex} imul $src1:r8",
    mcfmt = "EVEX.128.MAP4.W0 F6 /5(src1)"
)]
#[derive(PartialEq)]
pub struct ImulEvexR8 {
    pub src1: ValueId,
    pub al: ValueId,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
