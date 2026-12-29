use super::*;

/// `pmovsxwq`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovsxwq_rr",
    asmfmt = "pmovsxwq $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 24 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovsxwqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
