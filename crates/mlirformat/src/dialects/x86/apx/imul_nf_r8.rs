use super::*;

/// `imul`（寄存器）
#[mlir::op(
    "x86.imul_nf_r8",
    asmfmt = "{nf} imul $src1:r8",
    mcfmt = "EVEX.128.MAP4.W0.NF F6 /5(src1)"
)]
#[derive(PartialEq)]
pub struct ImulNfR8 {
    pub src1: ValueId,
    pub al: ValueId,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
}
