use super::*;

/// `cvttpd2pi`（寄存器、寄存器）
#[mlir::op(
    "x86.cvttpd2pi_rr",
    asmfmt = "cvttpd2pi $dst:mm1, $src1:xmm2",
    mcfmt = "66 0F 2C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvttpd2piRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
