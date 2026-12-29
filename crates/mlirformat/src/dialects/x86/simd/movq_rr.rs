use super::*;

/// `movq`（寄存器、寄存器）
#[mlir::op(
    "x86.movq_rr",
    asmfmt = "movq $dst:xmm1, $src1:xmm2",
    mcfmt = "F3 0F 7E /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
