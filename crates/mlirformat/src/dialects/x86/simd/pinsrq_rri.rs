use super::*;

/// `pinsrq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pinsrq_rri",
    asmfmt = "pinsrq $dst:xmm1, $src2:r64, $imm:imm8",
    mcfmt = "66 REX.W 0F 3A 22 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PinsrqRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
