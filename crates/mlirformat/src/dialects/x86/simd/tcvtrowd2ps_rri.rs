use super::*;

/// `tcvtrowd2ps`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.tcvtrowd2ps_rri",
    asmfmt = "tcvtrowd2ps $dst:zmm1, $src1:tmm2, $imm:imm8",
    mcfmt = "EVEX.512.F3.0F3A.W0 07 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Tcvtrowd2psRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
