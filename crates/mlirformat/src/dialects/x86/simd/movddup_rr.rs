use super::*;

/// `movddup`（寄存器、寄存器）
#[mlir::op(
    "x86.movddup_rr",
    asmfmt = "movddup $dst:xmm1, $src1:xmm2",
    mcfmt = "F2 0F 12 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovddupRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
