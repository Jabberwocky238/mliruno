use super::*;

/// `movq2dq`（寄存器、寄存器）
#[mlir::op(
    "x86.movq2dq_rr",
    asmfmt = "movq2dq $dst:xmm1, $src1:mm2",
    mcfmt = "F3 0F D6 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Movq2dqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
