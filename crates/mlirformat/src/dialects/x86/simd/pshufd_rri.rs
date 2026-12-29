use super::*;

/// `pshufd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pshufd_rri",
    asmfmt = "pshufd $dst:xmm1, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F 70 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PshufdRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
