use super::*;

/// `psllq`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.psllq_xi",
    asmfmt = "psllq $dst:mm1, $imm:imm8",
    mcfmt = "0F 73 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsllqXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
