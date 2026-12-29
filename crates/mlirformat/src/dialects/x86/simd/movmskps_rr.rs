use super::*;

/// `movmskps`（寄存器、寄存器）
#[mlir::op(
    "x86.movmskps_rr",
    asmfmt = "movmskps $dst:r32, $src1:xmm2",
    mcfmt = "0F 50 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovmskpsRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
