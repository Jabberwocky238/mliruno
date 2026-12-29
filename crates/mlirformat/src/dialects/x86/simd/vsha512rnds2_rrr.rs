use super::*;

/// `vsha512rnds2`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsha512rnds2_rrr",
    asmfmt = "vsha512rnds2 $dst:ymm1, $src2:ymm2, $src3:xmm3",
    mcfmt = "VEX.256.F2.0F38.W0(src2) CB /r({dst, src1}, src3)"
)]
#[derive(PartialEq)]
pub struct Vsha512rnds2Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Vreg,
}
