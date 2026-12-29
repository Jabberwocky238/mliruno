use super::*;

/// `psubsb`（寄存器、寄存器）
#[mlir::op(
    "x86.psubsb_rr",
    asmfmt = "psubsb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E8 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubsbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
