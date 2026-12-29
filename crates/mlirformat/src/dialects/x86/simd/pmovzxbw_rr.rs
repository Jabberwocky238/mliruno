use super::*;

/// `pmovzxbw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovzxbw_rr",
    asmfmt = "pmovzxbw $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 30 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovzxbwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
