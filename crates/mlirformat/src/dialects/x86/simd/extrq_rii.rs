use super::*;

/// `extrq`（寄存器、立即数、立即数）
#[mlir::op(
    "x86.extrq_rii",
    asmfmt = "extrq $dst:xmm1, $imm:imm8, $imm2:imm8",
    mcfmt = "66 0F 78 /0({dst, src1}) ib(imm) ib(imm2)"
)]
#[derive(PartialEq)]
pub struct ExtrqRii {
    pub src1: ValueId,
    pub imm: i64,
    pub imm2: i64,
    #[dtype]
    pub dst: Vreg,
}
