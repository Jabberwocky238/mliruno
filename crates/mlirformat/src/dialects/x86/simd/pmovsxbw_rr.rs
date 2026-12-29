use super::*;

/// `pmovsxbw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmovsxbw_rr",
    asmfmt = "pmovsxbw $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 20 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovsxbwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
