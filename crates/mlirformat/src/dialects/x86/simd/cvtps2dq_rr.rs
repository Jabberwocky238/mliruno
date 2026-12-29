use super::*;

/// `cvtps2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtps2dq_rr",
    asmfmt = "cvtps2dq $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 5B /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtps2dqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
