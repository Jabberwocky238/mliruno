use super::*;

/// `pmovzxdq`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovzxdq_rr",
    asmfmt = "pmovzxdq $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 35 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovzxdqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
