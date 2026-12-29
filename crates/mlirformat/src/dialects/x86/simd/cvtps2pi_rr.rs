use super::*;

/// `cvtps2pi`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtps2pi_rr",
    asmfmt = "cvtps2pi $dst:mm1, $src1:xmm2",
    mcfmt = "0F 2D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtps2piRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
