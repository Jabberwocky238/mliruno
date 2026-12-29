use super::*;

/// `aeskeygenassist`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.aeskeygenassist_rri",
    asmfmt = "aeskeygenassist $dst:xmm1, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A DF /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AeskeygenassistRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
