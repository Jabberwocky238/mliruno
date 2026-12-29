use super::*;

/// `psrlq`（寄存器、立即数）
#[mlir::op(
    "x86.psrlq_ri",
    asmfmt = "psrlq $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 73 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrlqRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
