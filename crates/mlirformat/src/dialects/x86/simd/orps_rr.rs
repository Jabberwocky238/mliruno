use super::*;

/// `orps`（寄存器、寄存器）
#[mlir::op(
    "x86.orps_rr",
    asmfmt = "orps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 56 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct OrpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
