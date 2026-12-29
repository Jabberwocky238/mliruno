use super::*;

/// `tcvtrowps2bf16l`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.tcvtrowps2bf16l_rri",
    asmfmt = "tcvtrowps2bf16l $dst:zmm1, $src1:tmm2, $imm:imm8",
    mcfmt = "EVEX.512.F3.0F3A.W0 77 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowps2bf16lRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
