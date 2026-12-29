use super::*;

/// `gf2p8affineinvqb`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.gf2p8affineinvqb_rri",
    asmfmt = "gf2p8affineinvqb $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A CF /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Gf2p8affineinvqbRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
