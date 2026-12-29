use super::*;

/// `vsha512msg1`（寄存器、寄存器）
#[mlir::op(
    "x86.vsha512msg1_rr",
    asmfmt = "vsha512msg1 $dst:ymm1, $src2:xmm2",
    mcfmt = "VEX.256.F2.0F38.W0 CC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Vsha512msg1Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
