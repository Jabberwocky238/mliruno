use super::*;

/// `vmovd`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovd_rr",
    asmfmt = "vmovd $dst:xmm1, $src1:xmm2",
    mcfmt = "EVEX.128.F3.0F.W0 7E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
