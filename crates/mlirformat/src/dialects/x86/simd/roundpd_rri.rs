use super::*;

/// `roundpd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.roundpd_rri",
    asmfmt = "roundpd $dst:xmm1, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 09 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RoundpdRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
