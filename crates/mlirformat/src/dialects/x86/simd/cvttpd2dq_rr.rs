use super::*;

/// `cvttpd2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.cvttpd2dq_rr",
    asmfmt = "cvttpd2dq $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F E6 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvttpd2dqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
