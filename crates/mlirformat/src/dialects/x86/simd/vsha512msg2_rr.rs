use super::*;

/// `vsha512msg2`（寄存器、寄存器）
#[mlir::op(
    "x86.vsha512msg2_rr",
    asmfmt = "vsha512msg2 $dst:ymm1, $src2:ymm2",
    mcfmt = "VEX.256.F2.0F38.W0 CD /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Vsha512msg2Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
