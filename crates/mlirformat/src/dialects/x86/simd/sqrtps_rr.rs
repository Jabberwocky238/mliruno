use super::*;

/// `sqrtps`（寄存器、寄存器）
#[mlir::op(
    "x86.sqrtps_rr",
    asmfmt = "sqrtps $dst:xmm1, $src1:xmm2",
    mcfmt = "0F 51 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct SqrtpsRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
