use super::*;

/// `pinsrb`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pinsrb_rri",
    asmfmt = "pinsrb $dst:xmm1, $src2:r32, $imm:imm8",
    mcfmt = "66 0F 3A 20 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PinsrbRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
