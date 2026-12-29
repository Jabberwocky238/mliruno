use super::*;

/// `psllw`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.psllw_xi",
    asmfmt = "psllw $dst:mm1, $imm:imm8",
    mcfmt = "0F 71 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsllwXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
