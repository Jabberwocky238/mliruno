use super::*;

/// `psllq`（寄存器、立即数）
#[mlir::op(
    "x86.psllq_ri",
    asmfmt = "psllq $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 73 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsllqRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
