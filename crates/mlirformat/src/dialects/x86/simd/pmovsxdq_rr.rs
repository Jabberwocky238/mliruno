use super::*;

/// `pmovsxdq`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovsxdq_rr",
    asmfmt = "pmovsxdq $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 25 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovsxdqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
