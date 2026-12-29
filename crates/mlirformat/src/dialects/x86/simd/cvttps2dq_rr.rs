use super::*;

/// `cvttps2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.cvttps2dq_rr",
    asmfmt = "cvttps2dq $dst:xmm1, $src1:xmm2",
    mcfmt = "F3 0F 5B /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvttps2dqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
