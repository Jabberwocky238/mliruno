use super::*;

/// `vsm3msg1`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsm3msg1_rrr",
    asmfmt = "vsm3msg1 $dst:xmm1, $src2:xmm2, $src3:xmm3",
    mcfmt = "VEX.128.0F38.W0(src2) DA /r({dst, src1}, src3)"
)]
#[derive(PartialEq)]
pub struct Vsm3msg1Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Vreg,
}
