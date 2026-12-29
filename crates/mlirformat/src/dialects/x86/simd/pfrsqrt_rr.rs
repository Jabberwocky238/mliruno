use super::*;

/// `pfrsqrt`（寄存器、寄存器）
#[mlir::op(
    "x86.pfrsqrt_rr",
    asmfmt = "pfrsqrt $dst:mm1, $src1:mm2",
    mcfmt = "0F 0F /r(dst, src1) 97"
)]
#[derive(PartialEq)]
pub struct PfrsqrtRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
