use super::*;

/// `tilemovrow`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.tilemovrow_rri",
    asmfmt = "tilemovrow $dst:zmm1, $src1:tmm2, $imm:imm8",
    mcfmt = "EVEX.512.66.0F3A.W0 07 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct TilemovrowRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
