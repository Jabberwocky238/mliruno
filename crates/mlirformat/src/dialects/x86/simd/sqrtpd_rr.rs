use super::*;

/// `sqrtpd`（寄存器、寄存器）
#[mlir::op(
    "x86.sqrtpd_rr",
    asmfmt = "sqrtpd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 51 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct SqrtpdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
