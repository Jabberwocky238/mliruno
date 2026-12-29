use super::*;

/// `rcpps`（寄存器、寄存器）
#[mlir::op(
    "x86.rcpps_rr",
    asmfmt = "rcpps $dst:xmm1, $src1:xmm2",
    mcfmt = "0F 53 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct RcppsRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
