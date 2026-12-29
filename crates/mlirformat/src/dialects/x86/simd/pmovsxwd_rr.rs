use super::*;

/// `pmovsxwd`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovsxwd_rr",
    asmfmt = "pmovsxwd $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 23 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovsxwdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
