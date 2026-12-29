use super::*;

/// `psllw`（寄存器、立即数）
#[mlir::op(
    "x86.psllw_ri",
    asmfmt = "psllw $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 71 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsllwRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
