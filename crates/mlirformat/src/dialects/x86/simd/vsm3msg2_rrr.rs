use super::*;

/// `vsm3msg2`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vsm3msg2_rrr",
    asmfmt = "vsm3msg2 $dst:xmm1, $src2:xmm2, $src3:xmm3",
    mcfmt = "VEX.128.66.0F38.W0(src2) DA /r({dst, src1}, src3)"
)]
#[derive(PartialEq)]
pub struct Vsm3msg2Rrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    #[dtype]
    pub dst: Vreg,
}
