use super::*;

/// `movsldup`（寄存器、寄存器）
#[mlir::op(
    "x86.movsldup_rr",
    asmfmt = "movsldup $dst:xmm1, $src1:xmm2",
    mcfmt = "F3 0F 12 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovsldupRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
