use super::*;

/// `tcvtrowps2phl`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.tcvtrowps2phl_rri",
    asmfmt = "tcvtrowps2phl $dst:zmm1, $src1:tmm2, $imm:imm8",
    mcfmt = "EVEX.512.F2.0F3A.W0 77 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowps2phlRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
