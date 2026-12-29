use super::*;

/// `psrlq`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.psrlq_xi",
    asmfmt = "psrlq $dst:mm1, $imm:imm8",
    mcfmt = "0F 73 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrlqXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
