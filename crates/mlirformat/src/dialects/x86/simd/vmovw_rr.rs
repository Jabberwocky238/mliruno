use super::*;

/// `vmovw`（寄存器、寄存器）
#[mlir::op(
    "x86.vmovw_rr",
    asmfmt = "vmovw $dst:xmm1, $src1:xmm2",
    mcfmt = "EVEX.128.F3.MAP5.W0 6E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VmovwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
