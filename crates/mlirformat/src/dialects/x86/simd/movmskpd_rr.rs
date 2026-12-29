use super::*;

/// `movmskpd`（寄存器、寄存器）
#[mlir::op(
    "x86.movmskpd_rr",
    asmfmt = "movmskpd $dst:r32, $src1:xmm2",
    mcfmt = "66 0F 50 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct MovmskpdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
