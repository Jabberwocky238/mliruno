use super::*;

/// `rcpss`（寄存器、寄存器）
#[mlir::op(
    "x86.rcpss_rr",
    asmfmt = "rcpss $dst:xmm1, $src2:xmm2",
    mcfmt = "F3 0F 53 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct RcpssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
