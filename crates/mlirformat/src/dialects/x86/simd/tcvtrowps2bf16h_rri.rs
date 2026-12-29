use super::*;

/// `tcvtrowps2bf16h`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.tcvtrowps2bf16h_rri",
    asmfmt = "tcvtrowps2bf16h $dst:zmm1, $src1:tmm2, $imm:imm8",
    mcfmt = "EVEX.512.F2.0F3A.W0 07 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowps2bf16hRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
