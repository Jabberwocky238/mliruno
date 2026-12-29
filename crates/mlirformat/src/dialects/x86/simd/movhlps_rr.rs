use super::*;

/// `movhlps`（寄存器、寄存器）
#[mlir::op(
    "x86.movhlps_rr",
    asmfmt = "movhlps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 12 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MovhlpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
