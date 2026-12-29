use super::*;

/// `pclmulqdq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pclmulqdq_rri",
    asmfmt = "pclmulqdq $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 44 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PclmulqdqRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
