use super::*;

/// `gf2p8affineqb`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.gf2p8affineqb_rri",
    asmfmt = "gf2p8affineqb $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A CE /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Gf2p8affineqbRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
