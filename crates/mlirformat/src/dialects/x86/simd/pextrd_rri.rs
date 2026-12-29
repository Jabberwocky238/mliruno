use super::*;

/// `pextrd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pextrd_rri",
    asmfmt = "pextrd $dst:r32, $src1:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 16 /r(src1, dst) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PextrdRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Gpr,
}
