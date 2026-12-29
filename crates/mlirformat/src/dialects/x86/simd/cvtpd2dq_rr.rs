use super::*;

/// `cvtpd2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtpd2dq_rr",
    asmfmt = "cvtpd2dq $dst:xmm1, $src1:xmm2",
    mcfmt = "F2 0F E6 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtpd2dqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
