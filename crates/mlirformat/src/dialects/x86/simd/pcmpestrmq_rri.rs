use super::*;

/// `pcmpestrmq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pcmpestrmq_rri",
    asmfmt = "pcmpestrmq $src1:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 REX.W 0F 3A 60 /r(src1, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PcmpestrmqRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rax: ValueId,
    pub rdx: ValueId,
    pub imm: i64,
    #[dtype]
    pub xmm0_out: Vreg,
    #[dtype]
    pub eflags: Eflags,
}
