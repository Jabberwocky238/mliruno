use super::*;

/// `cvttps2pi`（寄存器、寄存器）
#[mlir::op(
    "x86.cvttps2pi_rr",
    asmfmt = "cvttps2pi $dst:mm1, $src1:xmm2",
    mcfmt = "0F 2C /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvttps2piRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
