use super::*;

/// `tcvtrowps2phh`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.tcvtrowps2phh_rri",
    asmfmt = "tcvtrowps2phh $dst:zmm1, $src1:tmm2, $imm:imm8",
    mcfmt = "EVEX.512.0F3A.W0 07 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowps2phhRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
