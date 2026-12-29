use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_evex_r64",
    asmfmt = "{evex} imul $src1:r64",
    mcfmt = "EVEX.128.MAP4.W1 F7 /5(src1)"
)]
#[derive(PartialEq)]
pub struct ImulEvexR64 {
    pub src1: ValueId,
    pub rax: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
