use super::*;

/// `pmovsxbq`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovsxbq_rr",
    asmfmt = "pmovsxbq $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 22 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovsxbqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
