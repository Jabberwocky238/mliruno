use super::*;

/// `cvtpd2pi`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtpd2pi_rr",
    asmfmt = "cvtpd2pi $dst:mm1, $src1:xmm2",
    mcfmt = "66 0F 2D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtpd2piRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
