use super::*;

/// `movshdup`（寄存器、寄存器）
#[mlir::op(
    "x86.movshdup_rr",
    asmfmt = "movshdup $dst:xmm1, $src1:xmm2",
    mcfmt = "F3 0F 16 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovshdupRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
