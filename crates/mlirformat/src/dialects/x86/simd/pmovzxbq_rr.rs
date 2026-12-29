use super::*;

/// `pmovzxbq`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovzxbq_rr",
    asmfmt = "pmovzxbq $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 32 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovzxbqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
