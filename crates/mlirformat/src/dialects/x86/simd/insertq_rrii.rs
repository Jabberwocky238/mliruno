use super::*;

/// `insertq`（寄存器、寄存器、立即数、立即数）
#[mlir::op(
    "x86.insertq_rrii",
    asmfmt = "insertq $dst:xmm1, $src2:xmm2, $imm:imm8, $imm2:imm8",
    mcfmt = "F2 0F 78 /r({dst, src1}, src2) ib(imm) ib(imm2)"
)]
#[derive(PartialEq)]
pub struct InsertqRrii {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub imm2: i64,
    #[dtype]
    pub dst: Vreg,
}
