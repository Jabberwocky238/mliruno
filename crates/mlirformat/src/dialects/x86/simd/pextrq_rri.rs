use super::*;

/// `pextrq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pextrq_rri",
    asmfmt = "pextrq $dst:r64, $src1:xmm2, $imm:imm8",
    mcfmt = "66 REX.W 0F 3A 16 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PextrqRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Gpr,
}
